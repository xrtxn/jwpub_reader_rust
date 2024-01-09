use crate::read_from_db::get_bible_verses;

mod deobfuscator;
mod jwpub_unpack;
mod read_from_db;

const DB_PATH: &str = "src/assets/nwt_H.db";

fn main() {
    // jwpub_unpack::unzip_jwpub();

    let pubdata = get_pubdata(DB_PATH.to_string());
    #[cfg(debug_assertions)]
    assert_eq!("89_nwt_2017", &pubdata);

    let bible_verses = get_bible_verses(DB_PATH.to_string(), 0..2);
    for verse in bible_verses {
        let pubdata = get_pubdata(DB_PATH.to_string());

        let deobfuscator = deobfuscator::new(pubdata);
        let res = String::from_utf8(deobfuscator::deobfuscate_bytes(deobfuscator, &verse.content));
        println!("{}", res.unwrap());
    }
}

fn get_pubdata(path: String) -> String {
    let pubdata = read_from_db::get_publication_data(path);
    let pubdata: String = format!(
        "{}_{}_{}",
        pubdata.meps_language_index, pubdata.root_symbol, pubdata.publication_year
    );
    pubdata
}

#[cfg(test)]
mod tests {
    use crate::get_pubdata;
    use crate::{deobfuscator, DB_PATH};
    #[test]
    fn bible_deobfuscate() {
        let pubdata = get_pubdata(DB_PATH.to_string());

        #[cfg(debug_assertions)]
        assert_eq!("89_nwt_2017", &pubdata);

        let encrypted_data_bytes: Vec<u8> = vec![
            93, 203, 0, 122, 21, 187, 212, 68, 235, 117, 169, 121, 224, 170, 190, 40, 157, 98, 72,
            202, 7, 133, 156, 177, 167, 255, 29, 237, 138, 77, 199, 29, 231, 159, 110, 37, 73, 216,
            106, 83, 84, 108, 68, 27, 68, 218, 23, 204, 6, 218, 68, 10, 100, 233, 21, 135, 98, 7,
            77, 168, 109, 126, 48, 153, 146, 208, 49, 58, 62, 174, 142, 51, 186, 221, 96, 6, 37,
            111, 213, 80, 179, 28, 93, 243, 211, 29, 60, 176, 25, 12, 162, 2, 167, 219, 116, 131,
        ];

        let deobfuscator = deobfuscator::new(pubdata);
        let res = String::from_utf8(deobfuscator::deobfuscate_bytes(
            deobfuscator,
            // todo ?
            &encrypted_data_bytes,
        ))
        .unwrap();
        assert_eq!(
            r#"<span id="v1-1-1" class="v">Kezdetben teremtette Isten az eget és a földet.</span>"#
                .as_bytes(),
            res.as_bytes()
        );
    }
}
