use {
    super::Client,
    crate::{
        debug,
        utils::AppErr,
    },
    std::{
        io::{
            ErrorKind,
            Read,
        },
        net::TcpStream,
    },
};

impl Client {
    pub fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            req_buf: Vec::new(),
            content_len: None,
        }
    }

    pub fn set_content_len(&mut self, len: usize) { self.content_len = Some(len) }

    pub(super) fn read(&mut self) -> Option<AppErr> {
        let mut buf = [0u8; 16384];

        match self.stream.read(&mut buf) {
            Ok(bytes) if bytes > 0 => {
                self.req_buf
                    .extend_from_slice(&buf[..bytes]);
                None
            }
            Err(e) if e.kind() != ErrorKind::WouldBlock => Some(debug!(e).into()),
            _ => None,
        }
    }
}
