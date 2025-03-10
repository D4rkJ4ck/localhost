use {
    crate::{
        debug,
        utils::AppResult,
    },
    serde::Serialize,
    std::{
        fs::{
            self,
            ReadDir,
        },
        io,
        path::Path,
        time::SystemTime,
    },
};
#[derive(Debug, Serialize)]
pub(super) struct FileSystem {
    items: Vec<Item>,
}

#[derive(Debug, Serialize)]
pub(super) struct Item {
    name:          String,
    size:          u64,
    modified_at:   i64,
    is_dir:        bool,
    depth:         usize,
    in_upload_dir: bool,
}

impl FileSystem {
    fn get_content<P: AsRef<Path>>(path: P) -> Result<ReadDir, io::Error> { fs::read_dir(path) }

    pub(super) fn listing<P: AsRef<Path>>(
        path: P,
        recursive: bool,
        depth: usize,
    ) -> AppResult<Vec<Item>> {
        let mut items = Vec::new();
        let content = Self::get_content(path)?;

        for entry in debug!(content) {
            let entry = entry?;
            let metadata = entry.metadata()?;
            let full_path = entry.path();
            let is_in_upload = full_path
                .parent()
                .and_then(|p| p.file_name())
                .map(|name| name == "uploads")
                .unwrap_or(false);

            let name = entry
                .file_name()
                .into_string()
                .unwrap();
            let size = metadata.len();
            let modified_at = metadata.modified()?;
            let is_dir = metadata.is_dir();

            let item = Item {
                name,
                size,
                modified_at: modified_at
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64,
                is_dir,
                depth, // Add the current depth
                in_upload_dir: is_in_upload,
            };

            items.push(item);

            // Only recurse into directories if recursive flag is true
            if recursive && metadata.is_dir() {
                match Self::listing(&full_path, true, depth + 1) {
                    Ok(mut sub_items) => items.append(&mut sub_items),
                    Err(e) => eprintln!(
                        "Error accessing directory {}: {}",
                        full_path.display(),
                        e
                    ),
                }
            }
        }

        // println!("{:#?}", items);
        Ok(items)
    }
}
