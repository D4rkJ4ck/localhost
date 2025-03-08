use {
    super::{
        handler::{Delete, Handler, Http, Upload},
        Route, Router, Server,
    },
    crate::{
        message::{Method, Request, Resource, Response},
        utils::{HttpErr, HTTP},
    },
};

impl Route {
    pub fn has_valid_config(&self) -> bool {
        self.path.is_some() && self.methods.is_some() && self.session.is_some()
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
    //                             return Err("No error pages
    // configured".to_string())                         }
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
       let reformat_path = Self::reformat_path(path);
        if !self.get_session(&reformat_path) {
            dbg!(path);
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

    pub(crate) fn direct(&self, request: Request, server: &Server) -> Response {
        match &request.resource {
            Resource::Path(s) => {
                let path = if s == "/" {
                    "/"
                } else {
                    let route: Vec<&str> = s.split('/').collect();
                    match route.get(1) {
                        Some(&"") | None => "/",
                        Some(p) => p,
                    }
                };
                if !self.check_session(path, &request) {
                    if let Some(auth_page) = self.redirect(path) {
                        return Http::serve_auth(&auth_page).unwrap_or_else(|e| {
                            match self.get_error_page(e.status_code) {
                                Some(page) => Response::err(page, None),
                                None => Response::from(e),
                            }
                        });
                    } else {
                        return match self.get_error_page(404) {
                            Some(page) => Response::err(page, None),
                            None => Response::from(HttpErr::from(404)),
                        };
                    }
                };

                match path {
                    "upload" => match request.method {
                        Method::GET => Upload::serve_form(),
                        Method::POST => Upload::handle(&request),
                        Method::DELETE => Delete::delete(&request),
                        _ => Err(HttpErr::from(405)),
                    },
                    
                    _ => Http::handle(&request, server),
                }
            }
        }
        .unwrap_or_else(
            |e| match self.get_error_page(e.status_code) {
                Some(page) => Response::err(page, None),
                None => Response::from(e),
            },
        )
    }

    pub fn get_default_file(&self, path: &str) -> Option<String> {
        if let Some(routes) = &self.routes {
            for route in routes {
                if let Some(route_path) = &route.path {
                    if route_path == path {
                        return route.default_file.clone();
                    }
                }
            }
        }
        None
    }

    pub fn is_configured_path(&self, path: &str) -> bool {
        if let Some(routes) = &self.routes {
            for route in routes {
                if let Some(route_path) = &route.path {
                    if route_path == path {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn redirect(&self, path: &str) -> Option<String> {
        let reforme_path = Self::reformat_path(path);
        self.routes
            .as_ref()
            .and_then(|routes| {
                routes
                    .iter()
                    .find_map(|route| {
                        route
                            .path
                            .as_ref()
                            .and_then(|route_path| {
                                if Self::reformat_path(route_path) == reforme_path {
                                    route
                                        .redirect
                                        .as_ref()
                                        .and_then(|redirects| {
                                            redirects
                                                .get(&reforme_path)
                                                .cloned()
                                        })
                                } else {
                                    None
                                }
                            })
                    })
            })
    }

    fn reformat_path(path: &str) -> String {
        if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{}", path)
        }
    }

    fn routes(&self) -> &Vec<Route> {
        self.routes.as_ref().unwrap()
    }
}
