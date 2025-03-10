use {
    super::{
        external::Http,
        file_system::FileSystem,
    },
    crate::{
        debug,
        message::{
            Headers,
            Request,
            Resource,
            Response,
        },
        server::{
            external::Cgi,
            Server,
        },
        utils::{
            AppErr,
            HttpErr,
            HttpResult,
            HTTP,
            TEMPLATES,
        },
    },
    std::{
        fs,
        path::Path,
    },
    tera::Context,
};

impl Http {
    pub fn handle(req: &Request, server: &Server) -> HttpResult<Response> {
        // Get the path of static page resource being requested
        let Resource::Path(s) = &req.resource;

        let route: Vec<&str> = s.split("/").collect();
        // match route.iter().next_back() {
        //     Some(&"") => {
        //         let mut path = format!("public{}", s);
        //         if route.len() > 1 && route[1] == "public" {
        //             path = route[1..].join("/");
        //         }
               
        //         if let Some(default_file) = server.find_default_file(s) {
        //             return Self::serve_default(&default_file, debug!(&path), server.listing());
        //         }

        //         match !s.contains(".") {
        //             true => Self::serve_default("index.html", debug!(&path), server.listing()),
        //             _ => Self::serve_static(&path),
        //         }
        //     }
        //     _ => Err(AppErr::NotFound),
        // };
        
        let mut path = format!("public{}", s);
        if route.len() > 1 && route[1] == "public" {
            path = route[1..].join("/");
        }
       
        if let Some(default_file) = server.find_default_file(s) {
            return Self::serve_default(&default_file, debug!(&path), server.listing());
        }

        match !s.contains(".") {
            true => Self::serve_default("index.html", debug!(&path), server.listing()),
            _ => Self::serve_static(&path),
        }
    }

    fn serve_default(tmpl: &str, path: &str, list: bool) -> HttpResult<Response> {
        let mut ctx = Context::new();
        ctx.insert("title", "Rust");
        match FileSystem::listing(path, list) {
            Ok(items) => {
                ctx.insert("list", debug!(&items));
                ctx.insert("Size", &items.len());
            }
            Err(e) => {
                debug!(e);
                ctx.insert("Size", &0);
            }
        }

        let page = TEMPLATES
            .render(&tmpl, &ctx)
            .map_err(|e| AppErr::from(debug!(e)));

        match page {
            Ok(page) => Ok(Response::ok(None, page.as_bytes().to_vec())),
            Err(_) => Ok(Response::ok(None, Vec::new())),
        }
    }

    fn serve_static(path: &str) -> HttpResult<Response> {
        let mut headers = Headers::new();
        let filepath: Vec<&str> = path.split("/").collect();
        let final_path: String = filepath[1..].join("/");
        let mut cgi = false;
        // Déterminer le Content-Type en fonction de l'extension du fichier
        let content_type = match final_path.split('.').last() {
            Some("css") => "text/css",
            Some("js") => "text/javascript",
            Some("html") => "text/html",
            Some("json") => "application/json",
            Some("png") => "image/png",
            Some("jpg") | Some("jpeg") => "image/jpeg",
            Some("gif") => "image/gif",
            Some("py") => {
                cgi = true;
                "text/plain"
            }
            Some("svg") => "image/svg+xml",
            Some("txt") => "text/plain",
            Some("pdf") => "application/pdf",
            Some("xml") => "application/xml",
            Some("zip") => "application/zip",
            _ => "text/plain", // Type par défaut pour les fichiers inconnus
        };

        // Ajouter le Content-Type aux en-têtes
        headers.insert(
            "Content-Type".to_string(),
            content_type.to_string(),
        );

        println!("final path{}", final_path);

        if !Path::exists(Path::new(&final_path)) {
            let _ = HttpErr::from(404);
        }
        // Charger le contenu du fichier
        let content = fs::read(&final_path)?;

        // Retourner la réponse avec les en-têtes et le contenu
        if cgi {
            match Cgi::interprete_python(&final_path) {
                Ok(res) => {
                    // Traitement en cas de succès avec la sortie du script Python
                    Ok(Response::ok(Some(headers), res))
                    // Utilisez res comme nécessaire
                }
                Err(err) => {
                    // Journaliser l'erreur et retourner une réponse d'erreur
                    eprintln!("Erreur d'exécution Python: {:?}", err);
                    return Err(debug!(HttpErr::from(500)));
                }
            }
        }
        else {
            Ok(Response::ok(Some(headers), content))
        }
    }

    pub fn serve_auth(path: &str) -> HttpResult<Response> {
        let session_id = match HTTP.write() {
            Ok(mut http) => http
                .session_store
                .create_session(),
            Err(e) => {
                debug!(e);
                return Err(debug!(HttpErr::from(500)));
            }
        };
        let mut headers = Headers::new();

        headers.insert(
            "Set-Cookie".to_string(),
            format!("session_id={}; Path=/; HttpOnly", session_id),
        );

        headers.insert(
            "Content-Type".to_string(),
            "text/html".to_string(),
        );

        let mut ctx = Context::new();
        ctx.insert("title", "Authentication");

        let page = TEMPLATES
            .render(&path, &ctx)
            .map_err(|e| AppErr::from(debug!(e)))?;

        Ok(Response::ok(
            Some(headers),
            page.as_bytes().to_vec(),
        ))
    }
}
