// #[allow(non_snake_case)]
// mod des;
// use std::io;

// use crate::des::{DES, Decryption, Encrypt};
// fn main() {
//     println!("Hello, Welcome to DES!");
//     let mut key =String::new();
//     println!("Enter Key");
//     io::stdin().read_line(&mut key).unwrap();
//      let a=Encrypt(key);
//       let rev_key: Vec<_> = a.iter().rev().cloned().collect();



//    let mut plaintext = String::new();
//      println!("Enter the plaintext: ");
//       io::stdin().read_line(&mut plaintext).unwrap();
//     // println!("The plaintext is: {}", plaintext);
//      let b=DES(plaintext,a.clone());
//    // println!("{:?}",b);
//      // println!("{}",b.len());



//    let Original =Decryption(b, rev_key);
//    println!("Original text = {:?}",Original);

// //       println!("{}",Original.len());
// }



//  //  println!("{}",k2.len());       

//     // let mut plaintext = String::new();
//     // println!("Enter the plaintext: ");
//     //   io::stdin().read_line(&mut plaintext).unwrap();
//     // println!("The plaintext is: {}", plaintext);




#[allow(non_snake_case)]
mod des;
use std::io;
use std::time::Instant;

use crate::des::{DES, Decryption, Encrypt};

fn main() {
    println!("Hello, Welcome to DES!");

    // Read key from stdin
    let mut key = String::new();
    println!("Enter Key:");
    io::stdin().read_line(&mut key).unwrap();
    let a = Encrypt(key.trim().to_string());  // trim to remove newline
    let rev_key: Vec<_> = a.iter().rev().cloned().collect();

    // Read plaintext from stdin
    let mut plaintext = String::new();
    println!("Enter the plaintext:");
    io::stdin().read_line(&mut plaintext).unwrap();
    let plaintext = plaintext.trim().to_string();

    // Measure encryption time
    let start = Instant::now();
    let cipher = DES(plaintext.clone(), a.clone());
    let duration = start.elapsed();
    println!("Single-block encryption took: {:?}", duration);

    // Decrypt to verify correctness
    let original = Decryption(cipher, rev_key);
    println!("Original text = {:?}", original);
}
