use std::io;
use std::fs;

fn main() {
    call(var());
    let _ = file_read();
}

fn var() -> i32 {
    let x = 5;
    x
}

fn call(x: i32) {
    println!("{}", x);
}

fn file_read() -> Result<String, io::Error>  {
    let result = fs::read_to_string("file.txt");

    match &result {
        Ok(content) => println!("성공: {}", content),
        Err(e) => println!("실패: {}", e),
    }

    result
}