use aes::cipher::generic_array::GenericArray;
use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use aes::Aes128;
use cbc::Decryptor;
use std::io::Read;

type Aes128CbcDec = cbc::Decryptor<Aes128>;

/// Can be used to create a decryptor for a single publication
pub fn new(str: String) -> Decryptor<Aes128> {
    let mut secret_key = [0u8; 16];
    let mut initialization_vector = [0u8; 16];

    //todo replace ring with something lighter
    let digest = ring::digest::digest(&ring::digest::SHA256, str.as_bytes());

    let secret_bytes: Vec<u8> = Vec::from([
        17, 203, 181, 88, 126, 50, 132, 109, 76, 38, 121, 12, 99, 61, 162, 137, 246, 111, 229, 132,
        42, 58, 88, 92, 225, 188, 58, 41, 74, 245, 173, 167,
    ])
    .into();

    for i in 0..digest.as_ref().len() / 2 {
        secret_key[i] = secret_bytes[i] ^ digest.as_ref()[i];
        initialization_vector[i] = secret_bytes[digest.as_ref().len() / 2 + i]
            ^ digest.as_ref()[digest.as_ref().len() / 2 + i];
    }

    let secret_key = GenericArray::clone_from_slice(&secret_key[0..16]);
    let initialization_vector = GenericArray::clone_from_slice(&initialization_vector[0..16]);

    let decryptor = Aes128CbcDec::new(&secret_key, &initialization_vector);
    decryptor
}

pub fn deobfuscate_bytes(decryptor: Decryptor<Aes128>, encrypted_bytes: &Vec<u8>) -> Vec<u8> {
    let res = decryptor
        .decrypt_padded_vec_mut::<Pkcs7>(encrypted_bytes)
        .unwrap();

    let mut flate2 = flate2::read::ZlibDecoder::new(&res[..]);
    let mut buffer = Vec::new();
    flate2.read_to_end(&mut buffer).unwrap();

    return buffer;
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }
}
