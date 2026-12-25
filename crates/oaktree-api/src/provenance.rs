use oaktree_crypto::{HybridSignature, ObjectId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SignedStatement {
    #[schemars(description = "An in-toto statement with a SLSA v1 build record")]
    pub statement: Value,
    pub signature: HybridSignature,
}

operation! {
    "provenance.get" Get "/v1/repos/{org}/{repo}/provenance/{blob}"
    "Get signed proof of which job built a file, from which change"
    struct GetProvenance {
        blob: ObjectId,
        #[serde(default)]
        #[schemars(description = "The file name to put in the statement")]
        name: Option<String>,
    }
    repo ReadRepo => SignedStatement
}
