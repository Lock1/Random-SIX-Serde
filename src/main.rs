use std::{fs::File, io::Read};

use scraper::Html;

fn main() {
    println!("Hello, world!");
    let conn = rusqlite::Connection::open("dump.db")
        .unwrap();
    let mut statement = conn.prepare("SELECT COUNT(*) FROM OUTPUT_A;")
        .unwrap();
    let mut iter = statement.query_map([], |row| {
        row.get(0)
    }).unwrap();

    let value: u32 = iter.next().unwrap().unwrap();
    println!("output: {value}");

    // let mut file = File::open("./source/matkul/28041.html").unwrap();
    // let mut buf: String = String::new();
    // let _ = file.read_to_string(&mut buf);
    // let document = Html::parse_document(&buf);
    // println!("try: {:?}", document);
}
