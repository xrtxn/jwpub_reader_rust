mod deobfuscator;
mod read_from_db;

fn main() {
    let pubdata = read_from_db::get_publication_data("src/assets/nwt_H.db".to_string());
    let pubdata = format!("{}_{}_{}", pubdata.meps_language_index, pubdata.root_symbol, pubdata.publication_year);
    #[cfg(debug_assertions)]
    assert_eq!("89_nwt_2017".to_string(), pubdata);

    let encrypted_data_bytes: Vec<u8> = Vec::from([
        93, 203, 0, 122, 21, 187, 212, 68, 235, 117, 169, 121, 224, 170, 190, 40, 157, 98, 72, 202,
        7, 133, 156, 177, 167, 255, 29, 237, 138, 77, 199, 29, 231, 159, 110, 37, 73, 216, 106, 83,
        84, 108, 68, 27, 68, 218, 23, 204, 6, 218, 68, 10, 100, 233, 21, 135, 98, 7, 77, 168, 109,
        126, 48, 153, 146, 208, 49, 58, 62, 174, 142, 51, 186, 221, 96, 6, 37, 111, 213, 80, 179,
        28, 93, 243, 211, 29, 60, 176, 25, 12, 162, 2, 167, 219, 116, 131,
    ])
    .into();

    let deobfuscator = deobfuscator::new(pubdata);
    let res = String::from_utf8(deobfuscator::deobfuscate_bytes(
        deobfuscator,
        encrypted_data_bytes,
    ))
    .unwrap();
    println!("{}", res);
}
