use color_print::cprintln;

const ALLOWED_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ,.;-_+=<>()[]{}?!\n ";

fn encrypt_ceasar(plaintext: &String, key: i8) -> Result<String, &'static str> {
    let mut return_string: String = "".to_string();
    let plaintext = plaintext.to_uppercase(); 
    for x in plaintext.chars() {
        let y = match ALLOWED_CHARS.chars().position(|r: char| r == x) {
            Some(index) => index,
            None => return Err("plaintext not composed of allowed chars")
        };

        let char_index: usize = ((y as isize + key as isize).rem_euclid(ALLOWED_CHARS.len() as isize)) as usize;
        return_string.push(ALLOWED_CHARS.chars().collect::<Vec<char>>()[char_index]);
    }
    return Ok(return_string);
}

fn decrypt_ceasar(ciphertext: &String, key: i8) -> Result<String, &'static str> {
    return encrypt_ceasar(ciphertext, -key);
}

fn main() {
    println!();
    let key: i8 = 3;

    let plaintext: String = String::from("According to all known laws \nof aviation, \nthere is no way a bee \nshould be able to fly.").to_uppercase();
    cprintln!("<blue!>Plaintext:</blue!> \n{}\n", plaintext);

    let ciphertext: String = match encrypt_ceasar(&plaintext, key) {
        Ok(txt) => txt,
        Err(err) => panic!("{}", err)
    };
    cprintln!("<blue!>Ciphertext:</blue!> \n{}\n", ciphertext);

    let deciphered_plaintext: String = match decrypt_ceasar(&ciphertext, key) {
        Ok(txt) => txt,
        Err(err) => panic!("{}", err)
    };
    cprintln!("<blue!>Deciphered plaintext:</blue!> \n{}\n", deciphered_plaintext);
}
