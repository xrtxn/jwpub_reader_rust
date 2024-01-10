use crate::read_from_db::{get_bible_key, get_bible_verses};

mod deobfuscator;
mod jwpub_unpack;
mod read_from_db;

const DB_PATH: &str = "src/assets/nwt_H.db";

fn main() {
    let subscriber = tracing_subscriber::FmtSubscriber::new();
    tracing::subscriber::set_global_default(subscriber).unwrap();

    let pubdata = get_bible_key(DB_PATH.to_string());
    #[cfg(debug_assertions)]
    assert_eq!("89_nwt_2017", &pubdata);

    let bible_verses = get_bible_verses(DB_PATH.to_string(), 13762..13764);
    for verse in bible_verses {
        let pubdata = get_bible_key(DB_PATH.to_string());

        let deobfuscator = deobfuscator::new(pubdata);
        let res = String::from_utf8(deobfuscator::deobfuscate_bytes(
            deobfuscator,
            &verse.content,
        ));
        println!("{}", res.unwrap());
    }
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;
    use tracing::debug;
    use crate::{deobfuscator, DB_PATH};
    use crate::read_from_db::{get_magazine_key, get_bible_key, BibleVerse};

    #[test]
    fn bible_deobfuscate() {
        let pubdata = get_bible_key(DB_PATH.to_string());

        assert_eq!("89_nwt_2017", &pubdata);

        let encrypted_data_bytes: Vec<u8> = Vec::from([
            93, 203, 0, 122, 21, 187, 212, 68, 235, 117, 169, 121, 224, 170, 190, 40, 157, 98, 72,
            202, 7, 133, 156, 177, 167, 255, 29, 237, 138, 77, 199, 29, 231, 159, 110, 37, 73, 216,
            106, 83, 84, 108, 68, 27, 68, 218, 23, 204, 6, 218, 68, 10, 100, 233, 21, 135, 98, 7,
            77, 168, 109, 126, 48, 153, 146, 208, 49, 58, 62, 174, 142, 51, 186, 221, 96, 6, 37,
            111, 213, 80, 179, 28, 93, 243, 211, 29, 60, 176, 25, 12, 162, 2, 167, 219, 116, 131,
        ]);

        let deobfuscator = deobfuscator::new(pubdata);
        let res = String::from_utf8(deobfuscator::deobfuscate_bytes(
            deobfuscator,
            &encrypted_data_bytes,
        ))
        .unwrap();
        assert_eq!(
            r#"<span id="v1-1-1" class="v">Kezdetben teremtette Isten az eget és a földet.</span>"#
                .as_bytes(),
            res.as_bytes()
        );
    }
    #[test]
    fn magazine_deobfuscate() {
        let pubdata = get_magazine_key("src/assets/g_E_202311.db".to_string());
        assert_eq!(pubdata.as_bytes(), "0_g23_2023_20231100".as_bytes());

        let deobfuscator = deobfuscator::new(pubdata);

        let conn = Connection::open("src/assets/g_E_202311.db").unwrap();
        let mut stmt = conn
            .prepare("SELECT Content FROM Document WHERE Title LIKE 'Fresh Water';")
            .unwrap();
        let rows = stmt
            .query_map([], |row| {
                Ok(BibleVerse {
                    content: row.get(0).unwrap(),
                })
            })
            .unwrap();
        let mut bible_verses: Vec<BibleVerse> = Vec::new();
        for row in rows {
            bible_verses.push(row.unwrap());
        }

        let res = String::from_utf8(deobfuscator::deobfuscate_bytes(
            deobfuscator,
            &bible_verses.get(0).unwrap().content,
        ))
        .unwrap();

        debug!("{}", res);
    }
}
