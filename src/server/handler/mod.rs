mod cgi;
mod file_system;
pub mod http;
mod upload;
mod delete;

use {
    super::SessionStore,
    crate::{
        message::{
            Request,
            Response,
        },
        utils::HttpResult,
    },
    file_system::FileSystem,
    serde::{
        Deserialize,
        Serialize,
    },
    std::collections::HashMap,
};

pub trait Handler {
    fn handle(req: &Request) -> HttpResult<Response>;
}

#[derive(Serialize, Deserialize)]
pub struct Http {
    pub session_store: SessionStore,
}

type Interpreters = HashMap<String, String>;

/// Common Gateway Interface
#[derive(Serialize, Deserialize)]
pub struct Cgi {
    interpreters: Option<Interpreters>,
}

pub struct Upload;
pub struct Delete;
