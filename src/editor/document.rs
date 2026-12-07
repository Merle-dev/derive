use std::{io::Write, path::PathBuf, rc::Rc, str::FromStr};

use lsp_types::{SemanticToken, Uri};
use ropey::Rope;

pub struct FilePath(String);

pub struct Document {
    pub file: FilePath,
    pub rope: Rope,
    pub semantic_tokens: Option<Rc<Vec<SemanticToken>>>,
}

impl FilePath {
    pub fn new(path: String) -> anyhow::Result<Self> {
        Ok(Self(
            PathBuf::from_str(&path)?.to_str().unwrap().to_string(),
        ))
    }
    pub fn path(&self) -> PathBuf {
        PathBuf::from_str(&self.0).unwrap()
    }
    pub fn uri(&self) -> anyhow::Result<Uri> {
        Ok(Uri::from_str(&format!("file://{}", self.0))?)
    }
    pub fn as_string(&self) -> &String {
        &self.0
    }
}

impl Document {
    pub fn write(&self) -> anyhow::Result<()> {
        let mut file = std::fs::File::create(self.file.path())?;
        file.write_all(self.rope.to_string().as_bytes())?;
        Ok(())
    }
}
