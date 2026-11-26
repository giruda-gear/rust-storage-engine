use std::fs::{self, File};
use std::io::Write;

use crate::page::Page;

pub struct PageStorage {
    file_path: String,
}

impl PageStorage {
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }

    pub fn write_page(&self, page: &Page) -> std::io::Result<()> {
        let mut file = File::create(&self.file_path)?;
        file.write_all(page.as_bytes())?;

        Ok(())
    }

    pub fn read_page(&self) -> std::io::Result<Page> {
        let bytes = fs::read(&self.file_path)?;
        let page = Page::from_bytes(&bytes);

        Ok(page)
    }
}
