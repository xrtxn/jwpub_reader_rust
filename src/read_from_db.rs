use rusqlite::{Connection};

///Needed for deobfuscating publication
pub struct PublicationInfo {
    pub meps_language_index: u16,
    pub root_symbol: String,
    pub publication_year: u16,
}

//meh code
pub fn get_publication_data(db_path: String) -> PublicationInfo {
    let mut conn = Connection::open(db_path).unwrap();

    let mut stmt = conn
        .prepare(
            "SELECT MepsLanguageIndex, RootSymbol, Year FROM Publication WHERE PublicationId = 1",
        )
        .unwrap();
    let mut publication_info = stmt
        .query_map([], |row| {
            Ok(PublicationInfo {
                meps_language_index: row.get(0).unwrap(),
                root_symbol: row.get(1).unwrap(),
                publication_year: row.get(2).unwrap(),
            })
        })
        .unwrap();
    publication_info.next().unwrap().unwrap()
}
