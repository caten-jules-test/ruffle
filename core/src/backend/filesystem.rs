use std::path::{Path, PathBuf};

pub trait FileSystemBackend: Send + Sync {
    fn get_application_directory(&self) -> PathBuf;
    fn get_application_storage_directory(&self) -> PathBuf;
    fn get_documents_directory(&self) -> PathBuf;
    fn get_user_directory(&self) -> PathBuf;
    fn get_desktop_directory(&self) -> PathBuf;

    fn exists(&self, path: &Path) -> bool;
    fn is_directory(&self, path: &Path) -> bool;
    fn is_file(&self, path: &Path) -> bool;
    fn read_directory(&self, path: &Path) -> Result<Vec<PathBuf>, std::io::Error>;
    fn create_directory(&self, path: &Path) -> Result<(), std::io::Error>;
    fn remove_directory(&self, path: &Path, recursive: bool) -> Result<(), std::io::Error>;
    fn remove_file(&self, path: &Path) -> Result<(), std::io::Error>;
    fn rename(&self, from: &Path, to: &Path, overwrite: bool) -> Result<(), std::io::Error>;
    fn copy(&self, from: &Path, to: &Path, overwrite: bool) -> Result<u64, std::io::Error>;
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, std::io::Error>;
}

/// A FileSystemBackend that does nothing and returns empty paths.
#[derive(Default)]
pub struct NullFileSystemBackend {}

impl NullFileSystemBackend {
    pub fn new() -> Self {
        Self::default()
    }
}

impl FileSystemBackend for NullFileSystemBackend {
    fn get_application_directory(&self) -> PathBuf { PathBuf::new() }
    fn get_application_storage_directory(&self) -> PathBuf { PathBuf::new() }
    fn get_documents_directory(&self) -> PathBuf { PathBuf::new() }
    fn get_user_directory(&self) -> PathBuf { PathBuf::new() }
    fn get_desktop_directory(&self) -> PathBuf { PathBuf::new() }

    fn exists(&self, _path: &Path) -> bool { false }
    fn is_directory(&self, _path: &Path) -> bool { false }
    fn is_file(&self, _path: &Path) -> bool { false }
    fn read_directory(&self, _path: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
        Err(std::io::Error::new(std::io::ErrorKind::Other, "Not supported"))
    }
    fn create_directory(&self, _path: &Path) -> Result<(), std::io::Error> {
        Err(std::io::Error::new(std::io::ErrorKind::Other, "Not supported"))
    }
    fn remove_directory(&self, _path: &Path, _recursive: bool) -> Result<(), std::io::Error> {
        Err(std::io::Error::new(std::io::ErrorKind::Other, "Not supported"))
    }
    fn remove_file(&self, _path: &Path) -> Result<(), std::io::Error> {
        Err(std::io::Error::new(std::io::ErrorKind::Other, "Not supported"))
    }
    fn rename(&self, _from: &Path, _to: &Path, _overwrite: bool) -> Result<(), std::io::Error> {
        Err(std::io::Error::new(std::io::ErrorKind::Other, "Not supported"))
    }
    fn copy(&self, _from: &Path, _to: &Path, _overwrite: bool) -> Result<u64, std::io::Error> {
        Err(std::io::Error::new(std::io::ErrorKind::Other, "Not supported"))
    }
    fn canonicalize(&self, _path: &Path) -> Result<PathBuf, std::io::Error> {
        Err(std::io::Error::new(std::io::ErrorKind::Other, "Not supported"))
    }
}
