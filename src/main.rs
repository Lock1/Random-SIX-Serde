use std::{fs::{File, read_dir, remove_file}, io::{Read, Write}, sync::LazyLock};

use rusqlite::Connection;
use scraper::{ElementRef, Html, Selector};



#[derive(Debug)]
pub struct Localized {
    id: String,
    en: String,
}

impl Localized {
    pub fn new((left, right): (String, String)) -> Localized {
        Localized { id: left, en: right, }
    }
}

#[derive(Debug)]
struct SIXMataKuliahID(String);

#[derive(Debug)]
pub struct SIXMataKuliahTableRow {
    id                 : SIXMataKuliahID,
    penyelenggara      : String,
    nama               : Localized,
    silabus_short      : Localized,
    silabus_long       : Localized,
    luaran             : Localized,
    mata_kuliah_terkait: String,
    kegiatan_penunjang : Localized,
    pustaka            : String,
    panduan_penilaian  : Localized,
    catatan_tambahan   : Localized,
}

impl SIXMataKuliahTableRow {
    const SQLITE_DDL: &str = "
        CREATE TABLE SIX_MATA_KULIAH (
            ID                    VARCHAR(16)    PRIMARY KEY,
            PENYELENGGARA         VARCHAR(64),
            NAMA                  VARCHAR(64),
            NAMA_EN               VARCHAR(64),
            SILABUS_SHORT         VARCHAR(1024),
            SILABUS_SHORT_EN      VARCHAR(1024),
            SILABUS_LONG          VARCHAR(1024),
            SILABUS_LONG_EN       VARCHAR(1024),
            LUARAN                VARCHAR(1024),
            LUARAN_EN             VARCHAR(1024),
            MATA_KULIAH_TERKAIT   VARCHAR(1024),
            KEGIATAN_PENUNJANG    VARCHAR(256),
            KEGIATAN_PENUNJANG_EN VARCHAR(256),
            PUSTAKA               VARCHAR(256),
            PANDUAN_PENILAIAN     VARCHAR(128),
            PANDUAN_PENILAIAN_EN  VARCHAR(128),
            CATATAN_TAMBAHAN      VARCHAR(128),
            CATATAN_TAMBAHAN_EN   VARCHAR(128)
        );
    ";

    const SQLITE_PREREQUISITE_DDL: &str = "
        CREATE TABLE SIX_MATA_KULIAH_PREREQUISITE (
            SERIAL_ID INTEGER     PRIMARY KEY,
            ROOT_ID   VARCHAR(16) REFERENCES SIX_MATA_KULIAH(ID),
            SUB_ID    VARCHAR(16) REFERENCES SIX_MATA_KULIAH(ID),
            COMMENT   VARCHAR(256)
        )
    ";

    pub fn create_table(connection: &mut Connection) {
        let _ = connection.prepare(SIXMataKuliahTableRow::SQLITE_DDL)
            .unwrap()
            .execute(());
        let _ = connection.prepare(SIXMataKuliahTableRow::SQLITE_PREREQUISITE_DDL)
            .unwrap()
            .execute(());
    }
}

#[derive(Debug)]
struct SIXMataKuliahPrerequisite {
    sub_id : String,
    comment: Option<String>,
}

impl SIXMataKuliahPrerequisite {
    #[inline]
    pub fn new(raw_mata_kuliah_terkait: &str) -> Vec<SIXMataKuliahPrerequisite> {
        return Html::parse_fragment(raw_mata_kuliah_terkait)
            .select(&LIST_ITEM_SELECTOR)
            .filter_map(parse_raw_list_item)
            .collect();

        static LIST_ITEM_SELECTOR : LazyLock<Selector> = LazyLock::new(|| Selector::parse("li")
            .expect("Anchor selector should never fail"));
        static ANCHOR_SELECTOR    : LazyLock<Selector> = LazyLock::new(|| Selector::parse("a")
            .expect("Anchor selector should never fail"));
        static SMALL_TEXT_SELECTOR: LazyLock<Selector> = LazyLock::new(|| Selector::parse("small")
            .expect("Anchor selector should never fail"));

        fn parse_raw_list_item<'a>(element: ElementRef<'a>) -> Option<SIXMataKuliahPrerequisite> {
            let sub_id = element.select(&ANCHOR_SELECTOR)
                .next()?
                .inner_html()
                .split_whitespace()
                .next()?
                .to_string();
            let comment = element.select(&SMALL_TEXT_SELECTOR)
                .next()
                .map(|e| e.inner_html());
            Some(SIXMataKuliahPrerequisite { sub_id, comment })
        }
    }
}



type ResultErrorString<T> = Result<T,String>;

fn perform_file_io_and_parse_html(filename: &str) -> ResultErrorString<SIXMataKuliahTableRow> {
    let mut buffer: String = String::new();
    let _                  = File::open(filename)
        .expect("Hardcoded path should never fail")
        .read_to_string(&mut buffer);
    let document           = Html::parse_document(&buffer);
    return parse_mata_kuliah(&mut document.select(&TABLE_ROW_SELECTOR));



    static TABLE_ROW_SELECTOR: LazyLock<Selector> = LazyLock::new(|| Selector::parse("tr")
        .expect("Table row selector should never fail"));

    fn parse_mata_kuliah<'a>(table_row_element: &mut impl Iterator<Item=ElementRef<'a>>) -> ResultErrorString<SIXMataKuliahTableRow> {
        let c1_kode_mata_kuliah       = extract_1_column_table("Kode Mata Kuliah", table_row_element.next())?;
        let Some(c1_kode_mata_kuliah) = c1_kode_mata_kuliah.split_whitespace().next() else { return Err(String::from("Kode mata kuliah should exist")); };
        let c2_penyelenggara          = extract_1_column_table("Penyelenggara", table_row_element.next())?;
        let _                         = table_row_element.next(); // Indonesia - Inggris header
        let c3_nama                   = extract_2_column_table("Nama Mata Kuliah", table_row_element.next())?;
        let c4_silabus_short          = extract_2_column_table("Silabus Ringkas", table_row_element.next())?;
        let c5_silabus_long           = extract_2_column_table("Silabus Lengkap", table_row_element.next())?;
        let c6_luaran                 = extract_2_column_table("Luaran (Outcomes)", table_row_element.next())?;
        let c7_mata_kuliah_terkait    = extract_1_column_table("Mata Kuliah Terkait", table_row_element.next())?;
        let c8_kegiatan_penunjang     = extract_2_column_table("Kegiatan Penunjang", table_row_element.next())?;
        let c9_pustaka                = extract_1_column_table("Pustaka", table_row_element.next())?;
        let c10_panduan_penilaian     = extract_2_column_table("Panduan Penilaian", table_row_element.next())?;
        let c11_catatan_tambahan      = extract_2_column_table("Catatan Tambahan", table_row_element.next())?;
        return Ok(SIXMataKuliahTableRow {
            id                 : SIXMataKuliahID(c1_kode_mata_kuliah.to_string()),
            penyelenggara      : c2_penyelenggara,
            nama               : Localized::new(c3_nama),
            silabus_short      : Localized::new(c4_silabus_short),
            silabus_long       : Localized::new(c5_silabus_long),
            luaran             : Localized::new(c6_luaran),
            mata_kuliah_terkait: c7_mata_kuliah_terkait,
            kegiatan_penunjang : Localized::new(c8_kegiatan_penunjang),
            pustaka            : c9_pustaka,
            panduan_penilaian  : Localized::new(c10_panduan_penilaian),
            catatan_tambahan   : Localized::new(c11_catatan_tambahan),
        });



        static TABLE_HEADER_SELECTOR: LazyLock<Selector> = LazyLock::new(|| Selector::parse("th")
            .expect("Table header selector should never fail"));
        static TABLE_DATA_SELECTOR  : LazyLock<Selector> = LazyLock::new(|| Selector::parse("td")
            .expect("Table data selector should never fail"));

        #[inline]
        fn filter_by_header_name<'a>(header_name: &'static str, element: &Option<ElementRef<'a>>) -> Option<ElementRef<'a>> {
            element.filter(|e| e.select(&TABLE_HEADER_SELECTOR).next()
                .map(|header| header.inner_html() == header_name)
                .unwrap_or(false)
            )
        }

        #[inline]
        fn extract_1_column_table<'a>(header_name: &'static str, element: Option<ElementRef<'a>>) -> ResultErrorString<String> {
            let table_data = filter_by_header_name(header_name, &element)
                .and_then(|e| e.select(&TABLE_DATA_SELECTOR).next());
            match table_data {
                Some(data) => Ok(data.inner_html()),
                None       => Err(format!("{header_name} header value should exist")),
            }
        }

        #[inline]
        fn extract_2_column_table<'a>(header_name: &'static str, element: Option<ElementRef<'a>>) -> ResultErrorString<(String,String)> {
            let table_value_iterator = filter_by_header_name(header_name, &element)
                .map(|e| e.select(&TABLE_DATA_SELECTOR));
            match table_value_iterator {
                Some(mut iterator) => {
                    Ok((
                        iterator.next().expect("Indonesia column exist").inner_html(),
                        iterator.next().expect("Inggris column exist").inner_html()
                    ))
                },
                None               => Err(format!("{header_name} header value should exist")),
            }
        }
    }
}

fn perform_insert_mata_kuliah_row(connection: &mut Connection, row: &SIXMataKuliahTableRow) -> Result<usize,rusqlite::Error>  {
    let mut statement = connection.prepare("
        INSERT INTO SIX_MATA_KULIAH (
            ID,
            PENYELENGGARA,
            NAMA,
            NAMA_EN,
            SILABUS_SHORT,
            SILABUS_SHORT_EN,
            SILABUS_LONG,
            SILABUS_LONG_EN,
            LUARAN,
            LUARAN_EN,
            MATA_KULIAH_TERKAIT,
            KEGIATAN_PENUNJANG,
            KEGIATAN_PENUNJANG_EN,
            PUSTAKA,
            PANDUAN_PENILAIAN,
            PANDUAN_PENILAIAN_EN,
            CATATAN_TAMBAHAN,
            CATATAN_TAMBAHAN_EN   
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18);
    ").expect("Hardcoded prepared SQL should never fail");
    statement.execute([
        &row.id.0,
        &row.penyelenggara,
        &row.nama.id,
        &row.nama.en,
        &row.silabus_short.id,
        &row.silabus_short.en,
        &row.silabus_long.id,
        &row.silabus_long.en,
        &row.luaran.id,
        &row.luaran.en,
        &row.mata_kuliah_terkait,
        &row.kegiatan_penunjang.id,
        &row.kegiatan_penunjang.en,
        &row.pustaka,
        &row.panduan_penilaian.id,
        &row.panduan_penilaian.en,
        &row.catatan_tambahan.id,
        &row.catatan_tambahan.en,
    ])
}

fn perform_insert_prerequisite(
    logger    : &mut Box<dyn FnMut(String)>,
    connection: &mut Connection,
    rows      : &[(SIXMataKuliahID,Vec<SIXMataKuliahPrerequisite>)],
) {
    let mut statement = connection.prepare("
        INSERT INTO SIX_MATA_KULIAH_PREREQUISITE (ROOT_ID, SUB_ID, COMMENT)
        VALUES (?1, ?2, ?3);
    ").expect("Hardcoded prepared SQL should never fail");
    rows.iter().for_each(|(id, prerequisites)| {
        prerequisites.iter().for_each(|prerequisite| {
            let result = statement.execute([
                &id.0,
                &prerequisite.sub_id,
                prerequisite.comment.as_ref().unwrap_or(&String::from("")),
            ]);
            logger(format!("Insert prerequisite code: {:?}", result));
        });
    });
}

fn perform_database_connection() -> Connection {
    let _              = remove_file("dump.db");
    let mut connection = rusqlite::Connection::open("dump.db")
        .expect("Local SQLite should never fail");
    SIXMataKuliahTableRow::create_table(&mut connection);
    connection
}

fn perform_create_logger() -> Box::<dyn FnMut(String)> {
    let _              = remove_file("log.txt");
    let mut log_output = File::open("log.txt")
        .unwrap_or_else(|_| File::create_new("log.txt").expect("File creation should never fail"));
    Box::new(move |arg: String| {
        let _ = log_output.write(arg.as_bytes());
    })
}

fn main() {
    let mut connection          = perform_database_connection();
    let mut logger              = perform_create_logger();
    let mut prerequisite_buffer = Vec::new();
    read_dir("source/matkul")
        .expect("Hardcoded path should never fail")
        .map(|path| {
            let path = path.expect("No error in static path")
                .path();
            perform_file_io_and_parse_html(path.to_str().expect("Expected hardcoded path does not contain bad values"))
        }).for_each(|parsed| match parsed {
            Ok(row) => {
                logger(format!("Kode Matkul: {:?}\n", row.id));
                let prerequisite = SIXMataKuliahPrerequisite::new(&row.mata_kuliah_terkait);
                if !prerequisite.is_empty() {
                    prerequisite_buffer.push((SIXMataKuliahID(row.id.0.clone()), prerequisite));
                }
                let insert_code = perform_insert_mata_kuliah_row(&mut connection, &row);
                logger(format!("Insert Code: {:?}\n\n", insert_code));
            },
            Err(error_string) => {
                logger(format!("Found bad HTML, error code: {:?}\n\n", error_string));
            },
        });
    perform_insert_prerequisite(&mut logger, &mut connection, &prerequisite_buffer);
}

