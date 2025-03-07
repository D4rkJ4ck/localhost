use {
    super::{
        handler::{Api, Cgi, Handler, Http, Upload},
        Route, Router,
    },
    crate::{
        debug,
        message::{Method, Request, Resource, Response},
        utils::{HttpErr, HTTP},
    },
    libc::DS,
    std::collections::HashMap,
};

impl Route {
    pub fn has_valid_config(&self) -> bool {
        self.path.is_some() && self.methods.is_some() && self.session.is_some()
    }

    pub fn path(&self) -> &str {
        self.path.as_ref().unwrap()
    }

    pub fn allowed_methods(&self) -> &Vec<String> {
        self.methods.as_ref().unwrap()
    }

    pub fn check_session(&self) -> bool {
        self.session.unwrap()
    }
}

impl Router {
    pub fn has_validate_config(&self) -> bool {
        if let Some(cgi) = &self.cgi {
            if !cgi.has_valid_config() {
                return false;
            }
        }
        self.routes.is_some()
            && self
                .routes
                .as_ref()
                .unwrap()
                .iter()
                .all(|route| route.has_valid_config())
    }

    pub fn get_session(&self, path: &str) -> bool {
        for route in self.routes() {
            if let Some(path_route) = &route.path {
                dbg!(path_route == path);
                dbg!(path);

                if path_route == path {
                    return route.check_session();
                }
            }
        }
        false
    }

    // pub fn error_pages(&self) -> Result<HashMap<String, String>, String> {
    //     match &self.error_pages {
    //         Some(pages) => {
    //             if pages.is_empty() {
    //                 Err("Error pages HashMap is empty".to_string())
    //             } else {
    //                 for key in pages.keys() {
    //                     match key.parse::<u16>() {
    //                         Ok(code) if code < 400 || code > 599 => {
    //                             return Err("No error pages configured".to_string())
    //                         }
    //                         Ok(_) => {}
    //                         Err(_) => {}
    //                     }
    //                 }
    //                 Ok(pages.clone())
    //             }
    //         }
    //         None => Err("No error pages configured".to_string()),
    //     }
    // }

    pub fn get_error_page(&self, error_code: u16) -> Option<&String> {
        match &self.error_pages {
            Some(pages) => pages.get(&error_code.to_string()),
            None => None,
        }
    }

    fn check_session(&self, path: &str, req: &Request) -> bool {
        if !self.get_session(path) {
            println!("Path doesn't require session");
            return true;
        }

        match HTTP.write() {
            Ok(mut http) => {
                let has_session = http.has_valid_session(req);
                println!("Session validation result: {}", has_session);
                has_session
            }
            Err(e) => {
                println!("Failed to access HTTP: {:?}", e);
                false
            }
        }
    }

    pub(crate) fn direct(&self, request: Request) -> Response {
        match &request.resource {
            Resource::Path(s) => {
                let route: Vec<&str> = s.split("/").collect();
                
                let path = match route.iter().next() {
                    Some(&"") => "/",
                    Some(p) => debug!(p),
                    None => "/",
                };
                
                // let path = if route[0].is_empty() { "/" } else { route[0] };
                println!("<=================================>");
                println!("<=====Path : {}=====>", path);
                println!("<=================================>");

                if !self.check_session(path, &request) || path == "auth" {
                    if let Some(auth_page) = self.redirect(path) {
                        return Http::serve_auth(&auth_page).unwrap_or_else(|e| {
                            match self.get_error_page(e.status_code) {
                                Some(page) => Response::err(page, None),
                                None => Response::from(e),
                            }
                        });
                    };
                };

                match path {
                    "api" => Api::handle(&request),
                    // "cgi" => Cgi::handle(&request),
                    "upload" => match request.method {
                        Method::GET => Upload::serve_form(),
                        Method::POST => Upload::handle(&request),
                        _ => Err(HttpErr::from(405)),
                    },
                    _ => Http::handle(&request),
                }
            }
        }
        .unwrap_or_else(|e| e.into())
    }

    pub fn redirect(&self, path: &str) -> Option<String> {
        let reforme_path = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{}", path)
        };

        if let Some(routes) = &self.routes {
            for route in routes {
                if let Some(route_path) = &route.path {
                    let reforme_route_path = if route_path.starts_with('/') {
                        route_path.to_string()
                    } else {
                        format!("/{}", route_path)
                    };

                    if reforme_route_path == reforme_path {
                        if let Some(redirects) = &route.redirect {
                            return redirects
                                .get("/auth")
                                .cloned();
                        }
                        if let Some(default_file) = &route.default_file {
                            return Some(default_file.clone());
                        }
                    }
                }
            }
        }
        None
    }

    fn routes(&self) -> &Vec<Route> {
        self.routes.as_ref().unwrap()
    }
}
