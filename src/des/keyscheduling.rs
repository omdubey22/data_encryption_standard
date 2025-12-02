


pub fn KeyToByte(key :String)-> Vec<u8>{
      
       let mut key= key.trim().to_string(); 
   //  println!("{}",key.len());    
     loop{
      if key.len()<8{
       key.push_str("0"); 
     }else if key.len()>8{
        panic!("key should be less than or equal to 8 bytes");
     }
     else{
        break;
     }
    }

    
     let mut Key_to_Byte = Vec::new();
     
     for byte in key.as_bytes(){
        let mut bit=0;
        for i in (0..8).rev(){
        bit = (byte >> i)&1;
        Key_to_Byte.push(bit);
        }
     }
       Key_to_Byte
    }


