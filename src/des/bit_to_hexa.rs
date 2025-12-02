pub fn bit_to_hexa_conversion(bits_vec:&mut Vec<u8>)-> String{
    let mut hexa = String::new();
    for bit in bits_vec.chunks(4){
        let mut val=    0u8;
        for(i,bit) in bit.iter().enumerate(){
              val |= bit << (3 - i);
        }
        hexa.push_str(&format!("{:x}",val));
    }

    hexa
}