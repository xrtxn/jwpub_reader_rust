use rusqlite::Connection;
use std::ops::Range;

struct BookKey {
    meps_language_index: u16,
    root_symbol: String,
    publication_year: u16,
}

///Needed for deobfuscating publication
pub struct MagazineKey {
    pub meps_language_index: u16,
    pub root_symbol: String,
    pub publication_year: u16,
    pub issue_tag_number: String,
}

pub struct BibleVerse {
    pub content: Vec<u8>,
}

//meh code
/// returns String key to unlock the publication
pub fn get_book_key(db_path: &str) -> String {
    let conn = Connection::open(db_path).unwrap();

    let mut stmt = conn
        .prepare(
            "SELECT MepsLanguageIndex, RootSymbol, Year FROM Publication WHERE PublicationId = 1",
        )
        .unwrap();
    let mut publication_info = stmt
        .query_map([], |row| {
            Ok(BookKey {
                meps_language_index: row.get(0).unwrap(),
                root_symbol: row.get(1).unwrap(),
                publication_year: row.get(2).unwrap(),
            })
        })
        .unwrap();
    let publication_info = publication_info.next().unwrap().unwrap();
    let publication_info: String = format!(
        "{}_{}_{}",
        publication_info.meps_language_index,
        publication_info.root_symbol,
        publication_info.publication_year
    );
    publication_info
}

pub fn get_magazine_key(db_path: &str) -> String {
    let conn = Connection::open(db_path).unwrap();

    let mut stmt = conn
        .prepare(
            "SELECT MepsLanguageIndex, RootSymbol, Year, IssueTagNumber FROM Publication WHERE PublicationId = 1",
        )
        .unwrap();
    let mut publication_info = stmt
        .query_map([], |row| {
            Ok(MagazineKey {
                meps_language_index: row.get(0).unwrap(),
                root_symbol: row.get(1).unwrap(),
                publication_year: row.get(2).unwrap(),
                issue_tag_number: row.get(3).unwrap(),
            })
        })
        .unwrap();
    let publication_info = publication_info.next().unwrap().unwrap();
    let publication_info: String = format!(
        "{}_{}_{}_{}",
        publication_info.meps_language_index,
        publication_info.root_symbol,
        publication_info.publication_year,
        publication_info.issue_tag_number
    );
    publication_info
}

pub fn get_bible_verses(db_path: &str, id: Range<u16>) -> Vec<BibleVerse> {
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
