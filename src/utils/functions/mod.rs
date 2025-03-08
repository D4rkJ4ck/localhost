mod http;
mod time;

#[cfg(target_os = "macos")]
pub use time::timeout;
pub use {
    http::{
        generate_session_id,
        get_session_id,
        process_header_line,
        process_req_line,
        find_bytes,
    },
    time::get_current_timestamp,
};
