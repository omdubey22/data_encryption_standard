#[allow(non_snake_case)]
pub const PC1: [u8; 56] = [
    57, 49, 41, 33, 25, 17, 9,
    1, 58, 50, 42, 34, 26, 18,
    10, 2, 59, 51, 43, 35, 27,
    19, 11, 3, 60, 52, 44, 36,
    63, 55, 47, 39, 31, 23, 15,
    7, 62, 54, 46, 38, 30, 22,
    14, 6, 61, 53, 45, 37, 29,
    21, 13, 5, 28, 20, 12, 4,
];

pub const PC2_1BASED: [u8;48]= [
    14,17,11,24,1,5,
    3,28,15,6,21,10,
    23,19,12,4,26,8,
    16,7,27,20,13,2,
    41,52,31,37,47,55,
    30,40,51,45,33,48,
    44,49,39,56,34,53,
    46,42,50,36,29,32
];
 


pub fn Remove_Parity(key : Vec<u8>)->Vec<Vec<u8>>{

    let mut key_without_parity:Vec<u8> = Vec::new();
    for bit in 0..56{
        key_without_parity.push(key[PC1[bit] as usize - 1]);
    }
    Shift(&mut key_without_parity)
    
}




pub fn Shift(key_without_parity: &mut Vec<u8>)-> Vec<Vec<u8>>{
    let mut left  = key_without_parity[0..28].to_vec();
    let mut right = key_without_parity[28..56].to_vec();
    let mut roundKeys:Vec<Vec<u8>> = Vec::new();
   
        for i in 1..=16{
           
             
                if i==1 || i==2 || i==9 || i==16{
                          left.rotate_left(1);
                     right.rotate_left(1);   
                 }else {
             left.rotate_left(2);
             right.rotate_left(2);   
         }
        let mut combine_left_right= left.clone();
         combine_left_right.extend(right.clone());
        
         let mut round_after_shift:Vec<u8> = Vec::new();
        for i in 0..48{
        round_after_shift.push(combine_left_right[PC2_1BASED[i] as usize - 1]);
        
      }
        roundKeys.push(round_after_shift);

    }
         roundKeys
}



 //    combine_left_right.append(&mut left);
    //    combine_left_right.append(&mut right);
    
    //  for i in 0..48{
    //     round_after_shift[i]=combine_left_right[pc2_1based[i] as usize - 1];
        
    //  }
    //    roundKeys.push(round_after_shift);


    // }