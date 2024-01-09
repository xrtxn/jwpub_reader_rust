use rusqlite::Connection;
use std::ops::Range;

///Needed for deobfuscating publication
pub struct PublicationInfo {
    pub meps_language_index: u16,
    pub root_symbol: String,
    pub publication_year: u16,
}

pub struct BibleVerse {
    pub content: Vec<u8>,
}

//meh code
pub fn get_publication_data(db_path: String) -> PublicationInfo {
    let conn = Connection::open(db_path).unwrap();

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

pub fn get_bible_verses(db_path: String, id: Range<u16>) -> Vec<BibleVerse> {
    let conn = Connection::open(db_path).unwrap();
    let mut stmt = conn
        .prepare("SELECT Content FROM BibleVerse WHERE BibleVerseId BETWEEN ?1 AND ?2;")
        .unwrap();
    let rows = stmt
        .query_map([id.start, id.end], |row| {
            Ok(BibleVerse {
                content: row.get(0).unwrap(),
            })
        })
        .unwrap();
    let mut bible_verses: Vec<BibleVerse> = Vec::new();
    for row in rows {
        bible_verses.push(row.unwrap());
    }
    bible_verses
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }
}
