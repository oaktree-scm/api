use crate::operation::Page;
use oaktree_crypto::ObjectId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const DEFAULT_IMAGE: &str = "main";

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ImageManifest {
    pub digest: String,
    pub media_type: String,
    pub artifact_type: Option<String>,
    pub size: u64,
    pub blob: ObjectId,
    pub subject: Option<String>,
    pub pushed_by: String,
    pub pushed_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ImageTag {
    pub tag: String,
    pub digest: String,
    pub moved_by: String,
    pub moved_at_ns: i64,
}

pub fn main_image() -> String {
    DEFAULT_IMAGE.to_string()
}

operation! {
    "image.list" Get "/v1/repos/{org}/{repo}/images" "List image tags and what they point to"
    struct ListImages {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadArtifacts => Page<TaggedImage>
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TaggedImage {
    pub image: String,
    #[serde(flatten)]
    pub tag: ImageTag,
}

operation! {
    "image.manifests" Get "/v1/repos/{org}/{repo}/image-manifests"
    "List every version of an image, tagged or not"
    struct ListImageManifests {
        #[serde(default = "main_image")]
        image: String,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadArtifacts => Page<ImageManifest>
}

operation! {
    "image.delete" Delete "/v1/repos/{org}/{repo}/image-manifests/{reference}"
    "Delete an image tag, or a version by its digest"
    struct DeleteImage {
        reference: String,
        #[serde(default = "main_image")]
        image: String,
    }
    repo WriteArtifacts => ()
}
