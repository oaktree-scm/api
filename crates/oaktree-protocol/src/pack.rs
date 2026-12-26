use crate::ProtocolError;
use oaktree_core::{ObjectKind, RawCasWireFrame};
use oaktree_crypto::ObjectId;

const MAGIC: &[u8; 4] = b"OAK2";
const HEADER: usize = 42;
const END: u8 = 0;
const HELD: u8 = 255;
pub const LARGEST_PAYLOAD: usize = 64 << 20;

pub fn write_frame(out: &mut Vec<u8>, frame: &RawCasWireFrame) -> Result<(), ProtocolError> {
    let too_large = || ProtocolError::TooLarge {
        size: frame.payload.len(),
        limit: LARGEST_PAYLOAD,
    };
    let length = u32::try_from(frame.payload.len()).map_err(|_| too_large())?;
    if frame.payload.len() > LARGEST_PAYLOAD {
        return Err(too_large());
    }
    out.push(frame.kind.to_tag());
    out.push(u8::from(frame.compressed));
    out.extend_from_slice(&frame.raw_len.to_le_bytes());
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(frame.id.as_bytes());
    out.extend_from_slice(&frame.payload);
    Ok(())
}

pub fn write_held(out: &mut Vec<u8>, id: &ObjectId) {
    let start = out.len();
    out.resize(start + HEADER, 0);
    out[start] = HELD;
    out[start + 10..].copy_from_slice(id.as_bytes());
}

pub fn begin_pack() -> Vec<u8> {
    MAGIC.to_vec()
}

pub fn end_pack(out: &mut Vec<u8>, frames: u32) {
    let start = out.len();
    out.resize(start + HEADER, 0);
    out[start] = END;
    out[start + 2..start + 6].copy_from_slice(&frames.to_le_bytes());
}

#[derive(Default)]
pub struct PackReader {
    held: Vec<u8>,
    begun: bool,
    frames: u32,
    over: bool,
    held_already: Vec<ObjectId>,
}

impl PackReader {
    pub fn take_held(&mut self) -> Vec<ObjectId> {
        std::mem::take(&mut self.held_already)
    }

    pub fn waiting(&self) -> usize {
        self.held.len()
    }

    pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<RawCasWireFrame>, ProtocolError> {
        self.held.extend_from_slice(bytes);
        let mut found = Vec::new();
        let mut at = 0;
        if !self.begun {
            let Some(start) = self.held.first_chunk::<4>() else {
                return Ok(found);
            };
            if start != MAGIC {
                return Err(ProtocolError::Damaged("this is not a pack".to_string()));
            }
            self.begun = true;
            at = MAGIC.len();
        }
        while let Some(header) = self.held[at..].first_chunk::<HEADER>() {
            if self.over {
                break;
            }
            let number = |from: usize| {
                let bytes = [header[from], header[from + 1], header[from + 2], header[from + 3]];
                u32::from_le_bytes(bytes)
            };
            if header[0] == END {
                if number(2) != self.frames {
                    return Err(ProtocolError::Damaged("objects are missing".to_string()));
                }
                self.over = true;
                at += HEADER;
                break;
            }
            let length = number(6) as usize;
            if length > LARGEST_PAYLOAD {
                return Err(ProtocolError::TooLarge {
                    size: length,
                    limit: LARGEST_PAYLOAD,
                });
            }
            let Some(payload) = self.held.get(at + HEADER..at + HEADER + length) else {
                break;
            };
            let mut id = [0u8; 32];
            id.copy_from_slice(&header[10..42]);
            if header[0] == HELD {
                self.held_already.push(ObjectId::from_bytes(id));
                self.frames = self.frames.saturating_add(1);
                at += HEADER;
                continue;
            }
            found.push(RawCasWireFrame {
                id: ObjectId::from_bytes(id),
                kind: ObjectKind::from_tag(header[0]).ok_or_else(|| {
                    let tag = header[0];
                    ProtocolError::Damaged(format!("corrupt storage frame: invalid object kind tag: {tag}"))
                })?,
                raw_len: number(2),
                compressed: header[1] == 1,
                payload: payload.to_vec(),
            });
            self.frames = self.frames.saturating_add(1);
            at += HEADER + length;
        }
        self.held.drain(..at);
        if self.over && !self.held.is_empty() {
            return Err(ProtocolError::Damaged("something follows the end".to_string()));
        }
        Ok(found)
    }

    pub fn finish(self) -> Result<(), ProtocolError> {
        if !self.held_already.is_empty() {
            return Err(ProtocolError::Damaged("objects were left out".to_string()));
        }
        if self.over { Ok(()) } else { Err(ProtocolError::CutOff) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(text: &[u8]) -> RawCasWireFrame {
        RawCasWireFrame::plain(ObjectKind::Chunk, text.to_vec())
    }

    #[test]
    fn packs_survive_any_split_and_notice_damage() -> Result<(), ProtocolError> {
        let frames = [frame(b"one"), frame(b""), frame(&[7; 5000])];
        let mut pack = begin_pack();
        for one in &frames {
            write_frame(&mut pack, one)?;
        }
        end_pack(&mut pack, 3);
        for size in [1, 7, 43, 4096, pack.len()] {
            let mut reader = PackReader::default();
            let mut found = Vec::new();
            for part in pack.chunks(size) {
                found.extend(reader.push(part)?);
            }
            reader.finish()?;
            assert_eq!(found, frames);
        }
        let mut cut = PackReader::default();
        cut.push(&pack[..pack.len() - 1])?;
        assert!(cut.finish().is_err());
        let mut short = begin_pack();
        write_frame(&mut short, &frames[0])?;
        end_pack(&mut short, 2);
        assert!(PackReader::default().push(&short).is_err());
        let mut pointing = begin_pack();
        write_held(&mut pointing, &frames[0].id);
        write_frame(&mut pointing, &frames[1])?;
        end_pack(&mut pointing, 2);
        let mut reader = PackReader::default();
        assert_eq!(reader.push(&pointing)?, frames[1..2]);
        assert_eq!(reader.take_held(), [frames[0].id]);
        reader.finish()?;
        let mut careless = PackReader::default();
        careless.push(&pointing)?;
        assert!(careless.finish().is_err());
        let mut extra = pack.clone();
        extra.push(1);
        assert!(PackReader::default().push(&extra).is_err());
        assert!(PackReader::default().push(b"nope").is_err());
        Ok(())
    }

    #[test]
    fn a_pack_keeps_its_format() -> Result<(), ProtocolError> {
        let kinds = [
            ObjectKind::Chunk,
            ObjectKind::BlobDescriptor,
            ObjectKind::Changeset,
            ObjectKind::TreeNode,
            ObjectKind::Derived,
        ];
        let mut pack = begin_pack();
        for kind in kinds {
            write_frame(&mut pack, &RawCasWireFrame::plain(kind, vec![1, 2, 3]))?;
        }
        let squeezed = RawCasWireFrame { raw_len: 300, compressed: true, ..frame(b"abc") };
        write_frame(&mut pack, &squeezed)?;
        write_held(&mut pack, &frame(b"held").id);
        end_pack(&mut pack, 7);
        assert_eq!(
            oaktree_crypto::sha256_hex(&pack),
            "44a9763a7499a0dbaca8dee27dee2e3b315a5fefdc02ea68d18743c396b08a0f"
        );
        let mut unknown = begin_pack();
        write_frame(&mut unknown, &frame(b"one"))?;
        unknown[4] = 9;
        let refused = PackReader::default().push(&unknown).map_err(|e| e.to_string());
        let known = "a pack is damaged: corrupt storage frame: invalid object kind tag: 9";
        assert_eq!(refused, Err(known.to_string()));
        Ok(())
    }
}
