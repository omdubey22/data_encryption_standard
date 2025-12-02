#[allow(non_snake_case)]
pub mod keyscheduling;
pub mod sbox;
pub mod feistail;
pub mod fp;
pub mod ip;
pub mod removeparity_pc1;
pub mod bit_to_hexa;

use keyscheduling::KeyToByte;
use ip::ip;
use feistail::feistail;
use bit_to_hexa::bit_to_hexa_conversion;

use crate::des::{fp::fp, removeparity_pc1::Remove_Parity};

pub fn Encrypt(key :String)->Vec<Vec<u8>>{
       let a= KeyToByte(key);
       Remove_Parity(a)
      
}

pub fn DES(plaintext:String,key:Vec<Vec<u8>>)->Vec<u8>{
       let bitplain=KeyToByte(plaintext)  ; 
      // println!("{:?}",bitplain);

       let a= ip(bitplain);
       let plain_bit=  feistail(a,key);
       let mut final_permutation= fp(plain_bit);
       let cipherText=  bit_to_hexa_conversion(&mut final_permutation);
       println!("Cipher Text = {}",cipherText); 
     final_permutation
     
}


pub fn Decryption(cipher_vec :Vec<u8>,key:Vec<Vec<u8>>)->String{
     let  after_ip= ip(cipher_vec);
     let after_feistal = feistail(after_ip,key);
     let after_fp = fp(after_feistal);
    let or= bits_to_string(&after_fp);
    or
  
}






pub fn bits_to_string(bits: &[u8]) -> String {
    let bytes: Vec<u8> = bits
        .chunks(8) // take 8 bits at a time
        .map(|chunk| {
            chunk.iter().fold(0u8, |acc, &b| (acc << 1) | b)
        })
        .collect();

    // Convert bytes to String (assumes valid UTF-8)
    String::from_utf8_lossy(&bytes).to_string()
}
