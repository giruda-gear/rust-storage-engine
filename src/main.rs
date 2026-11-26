mod page;
mod page_storage;

use page::Page;
use page_storage::PageStorage;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let storage = PageStorage::new(String::from("page.dat"));

    match args.get(1).map(String::as_str) {
        Some("write") => {
            let mut page = Page::new(1);

            page.insert(10, 100);
            page.insert(20, 200);

            storage.write_page(&page)?;
        }
        Some("read") => {
            let page = storage.read_page()?;

            println!("Page ID: {}", page.id());
            println!("Key count: {}", page.key_count());
            println!("Key 10: {:?}", page.get(10));
            println!("Key 20: {:?}", page.get(20));
        }
        _ => {
            println!("Usage: cargo run -- <write|read>");
        }
    }
    Ok(())
}
