use aes::cipher::generic_array::GenericArray;
use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use aes::Aes128;
use cbc::Decryptor;
use std::io::Read;
use digest::Digest;

type Aes128CbcDec = cbc::Decryptor<Aes128>;

//todo add detection to identify publication type
/// Can be used to create a decryptor for a single publication

pub struct Deobfuscator {
    decryptor: Decryptor<Aes128>,
}

impl Deobfuscator {
    pub fn new(str: String) -> Self {
        let mut secret_key = [0u8; 16];
        let mut initialization_vector = [0u8; 16];

        let digest = sha2::Sha256::digest(str.as_bytes());

        let secret_bytes: Vec<u8> = Vec::from([
            17, 203, 181, 88, 126, 50, 132, 109, 76, 38, 121, 12, 99, 61, 162, 137, 246, 111, 229,
            132, 42, 58, 88, 92, 225, 188, 58, 41, 74, 245, 173, 167,
        ]);

        for i in 0..digest.to_vec().len() / 2 {
            secret_key[i] = secret_bytes[i] ^ digest.to_vec()[i];
            initialization_vector[i] = secret_bytes[digest.to_vec().len() / 2 + i]
                ^ digest.to_vec()[digest.to_vec().len() / 2 + i];
        }

        let secret_key = GenericArray::clone_from_slice(&secret_key[0..16]);
        let initialization_vector = GenericArray::clone_from_slice(&initialization_vector[0..16]);
        Self {
            decryptor: (Aes128CbcDec::new(&secret_key, &initialization_vector)),
        }
    }

    pub fn deobfuscate_bytes(&self, encrypted_bytes: &[u8]) -> Vec<u8> {
        //todo EXPENSIVE!
        let res = self
            .decryptor
            .clone()
            .decrypt_padded_vec_mut::<Pkcs7>(encrypted_bytes)
            .unwrap();

        let mut flate2 = flate2::read::ZlibDecoder::new(&res[..]);
        let mut buffer = Vec::new();
        flate2.read_to_end(&mut buffer).unwrap();

        buffer
    }
}
