use std::{collections::HashMap, fs};

use crate::{
    message::{Request, Resource, Response},
    utils::{HttpErr, HttpResult, TEMPLATES},
};

use super::Delete;

impl Delete {
    pub fn delete(req: &Request) -> HttpResult<Response> {
        let Resource::Path(s) = &req.resource;
        let root: Vec<&str> = s.split("/").collect();
        let file = root.last();
        let file = file.expect("invalid");
        let default_dir = format!(
            "{}/public/uploads",
            env!("CARGO_MANIFEST_DIR")
        );
        let path = format!("{}/{}", default_dir, file);
        
        match fs::remove_file(path) {
            Ok(_) => Err(HttpErr::from(200)),
            _ => Err(HttpErr::from(500)),
        }
    }
}
