use {
    super::Server,
    crate::{
        message::{
            Request,
            Resource,
            Response,
        },
        utils::{
            HttpErr,
            HttpResult,
        },
    },
    std::fs,
};

impl Server {
    pub(super) fn delete(&self, req: &Request) -> HttpResult<Response> {
        let Resource::Path(s) = &req.resource;

        let file_path = s.trim_start_matches("/public");
        let default_dir = format!("{}/public/", env!("CARGO_MANIFEST_DIR"));

        // Construire le chemin complet du fichier
        let path = format!("{}/{}", default_dir, file_path);
        println!("delete file path: {}", path);

        // Vérifier que le chemin n'essaie pas de sortir du répertoire (sécurité)
        let path_obj = std::path::Path::new(&path);

        if !path_obj.starts_with(&default_dir) {
            return Err(HttpErr::from(403)); // Forbidden
        }

        if path_obj.is_dir() {
            return match fs::remove_dir_all(path) {
                Ok(_) => Err(HttpErr::from(200)),
                _ => Err(HttpErr::from(500)),
            };
        }

        match fs::remove_file(path) {
            Ok(_) => Err(HttpErr::from(200)),
            _ => Err(HttpErr::from(500)),
        }
    }
}
