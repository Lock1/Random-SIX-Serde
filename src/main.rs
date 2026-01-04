use std::{fs::File, io::Read, sync::LazyLock};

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
pub struct SIXMataKuliahTableRow {
    id                 : String,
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
    pub const SQLITE_DDL: &str = "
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

    pub fn create_table(connection: Connection) {
        let _ = connection.prepare(SIXMataKuliahTableRow::SQLITE_DDL)
            .unwrap()
            .execute(());
    }
}

fn perform_file_io_and_parse_html(filename: &str) -> SIXMataKuliahTableRow {
    let mut buffer: String = String::new();
    let _                  = File::open(filename)
        .expect("Hardcoded path should never fail")
        .read_to_string(&mut buffer);
    let document           = Html::parse_document(&buffer);
    return parse_mata_kuliah(&mut document.select(&TABLE_ROW_SELECTOR));



    static TABLE_ROW_SELECTOR: LazyLock<Selector> = LazyLock::new(|| Selector::parse("tr")
        .expect("Table row selector should never fail"));

    fn parse_mata_kuliah<'a>(table_row_element: &mut impl Iterator<Item=ElementRef<'a>>) -> SIXMataKuliahTableRow {
        let c1_kode_mata_kuliah    = extract_1_column_table("Kode Mata Kuliah", table_row_element.next());
        let c1_kode_mata_kuliah    = c1_kode_mata_kuliah.split_whitespace()
            .next()
            .expect("Kode mata kuliah non-empty")
            .to_string();
        let c2_penyelenggara       = extract_1_column_table("Penyelenggara", table_row_element.next());
        let _                      = table_row_element.next(); // Indonesia - Inggris header
        let c3_nama                = extract_2_column_table("Nama Mata Kuliah", table_row_element.next());
        let c4_silabus_short       = extract_2_column_table("Silabus Ringkas", table_row_element.next());
        let c5_silabus_long        = extract_2_column_table("Silabus Lengkap", table_row_element.next());
        let c6_luaran              = extract_2_column_table("Luaran (Outcomes)", table_row_element.next());
        let c7_mata_kuliah_terkait = extract_1_column_table("Mata Kuliah Terkait", table_row_element.next());
        let c8_kegiatan_penunjang  = extract_2_column_table("Kegiatan Penunjang", table_row_element.next());
        let c9_pustaka             = extract_1_column_table("Pustaka", table_row_element.next());
        let c10_panduan_penilaian  = extract_2_column_table("Panduan Penilaian", table_row_element.next());
        let c11_catatan_tambahan   = extract_2_column_table("Catatan Tambahan", table_row_element.next());
        return SIXMataKuliahTableRow {
            id                 : c1_kode_mata_kuliah,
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
        };



        static TABLE_HEADER_SELECTOR: LazyLock<Selector> = LazyLock::new(|| Selector::parse("th")
            .expect("Table header selector should never fail"));
        static TABLE_DATA_SELECTOR  : LazyLock<Selector> = LazyLock::new(|| Selector::parse("td")
            .expect("Table data selector should never fail"));

        #[inline]
        fn extract_1_column_table<'a>(header_name: &'static str, element: Option<ElementRef<'a>>) -> String {
            element.filter(|e| e.select(&TABLE_HEADER_SELECTOR).next()
                .map(|header| header.inner_html() == header_name)
                .unwrap_or(false)
            ).and_then(|e| e.select(&TABLE_DATA_SELECTOR).next())
            .unwrap_or_else(|| panic!("{header_name} value exist"))
            .inner_html()
        }

        #[inline]
        fn extract_2_column_table<'a>(header_name: &'static str, element: Option<ElementRef<'a>>) -> (String,String) {
            let mut table_value_iterator = element.filter(|e| e.select(&TABLE_HEADER_SELECTOR).next()
                    .map(|header| header.inner_html() == header_name)
                    .unwrap_or(false)
                ).map(|e| e.select(&TABLE_DATA_SELECTOR))
                .unwrap_or_else(|| panic!("{header_name} value exist"));
            (
                table_value_iterator.next().expect("Indonesia column exist").inner_html(),
                table_value_iterator.next().expect("Inggris column exist").inner_html()
            )
        }
    }
}


fn perform_insert_mata_kuliah_row(connection: Connection, row: SIXMataKuliahTableRow) {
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
    let insert_code = statement.execute([
        row.id,
        row.penyelenggara,
        row.nama.id,
        row.nama.en,
        row.silabus_short.id,
        row.silabus_short.en,
        row.silabus_long.id,
        row.silabus_long.en,
        row.luaran.id,
        row.luaran.en,
        row.mata_kuliah_terkait,
        row.kegiatan_penunjang.id,
        row.kegiatan_penunjang.en,
        row.pustaka,
        row.panduan_penilaian.id,
        row.panduan_penilaian.en,
        row.catatan_tambahan.id,
        row.catatan_tambahan.en,
    ]);
    println!("what: {:?}", insert_code);
}


fn main() {
    let connection = rusqlite::Connection::open("dump.db")
        .unwrap();

    let row = perform_file_io_and_parse_html("source/matkul/42083.html");
    println!("{:?}", row);
    perform_insert_mata_kuliah_row(connection, row);

    // read_dir("source/matkul").unwrap()
    //     .for_each(|file| println!("file: {}", file.unwrap().path().to_str().unwrap()));
}

