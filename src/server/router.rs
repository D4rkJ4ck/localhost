use {
    super::{
        diouguefi::{
            Http,
            Upload,
        }, Route, Server
    },
    crate::{
        message::{
            Method,
            Request,
            Resource,
            Response,
        },
        utils::HttpErr,
    },
};

impl Server {
    pub fn get_error_page(&self, error_code: u16) -> Option<&String> {
        match &self.error_pages {
            Some(pages) => pages.get(&error_code.to_string()),
            None => None,
        }
    }
    pub fn get_route(&self, path: &str) -> Option<&Route> {
           if let Some(routes) = &self.routes {
               for route in routes {
                   if let Some(route_path) = &route.path {
                       if route_path == path {
                           return Some(route);
                       }
                   }
               }
           }
           None
       }


    pub(crate) fn direct(&self, request: &Request) -> Response {
        match &request.resource {
            Resource::Path(s) => {
                let path = if s == "/" {
                    "/"
                }
                else {
                    let route: Vec<&str> = s.split('/').collect();
                    match route.get(1) {
                        Some(&"") | None => "/",
                        Some(p) => p,
                    }
                };
                
                if let Some(route_p) = self.get_route(s) {
                    if let Some(methods) = &route_p.methods {
                        if !methods.contains(&request.method.to_string()) {
                            return match self.get_error_page(405) {
                                Some(page) => Response::err(page, None),
                                None => Response::from(HttpErr::from(405)),
                            };
                        }
                    }
                }
                if !self.check_session(path, &request) {
                    if let Some(auth_page) = self.redirect(path) {
                        return Http::serve_auth(&auth_page).unwrap_or_else(|e| {
                            match self.get_error_page(e.status_code) {
                                Some(page) => Response::err(page, None),
                                None => Response::from(e),
                            }
                        });
                    }
                    else {
                        return match self.get_error_page(404) {
                            Some(page) => Response::err(page, None),
                            None => Response::from(HttpErr::from(404)),
                        };
                    }
                };

                match request.method {
                    Method::GET => Http::handle(&request, self),
                    Method::POST => Upload::handle(&request),
                    Method::DELETE => self.delete(&request),
                    _ => Err(HttpErr::from(405)),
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

    pub fn find_default_file(&self, path: &str) -> Option<String> {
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
        if let Some(routes) = &self.routes {
            for route in routes {
                if let Some(route_path) = &route.path {
                    if route_path == path {
                        if let Some(redirects) = &route.redirect {
                            return redirects.get(path).cloned();
                        }
                    }
                }
            }
        }
        None
    }

    pub fn reformat_path(&self, path: &str) -> String {
        if path.starts_with('/') {
            path.to_string()
        }
        else {
            format!("/{}", path)
        }
    }
}
