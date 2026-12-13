use std::io;

fn main() {
    menu();
    let mut scelta = String::new();
    

    io::stdin()
        .read_line(&mut scelta)
        .expect("Error to reed the line");

    let number: i32 = match scelta.trim().parse(){
        Ok(n) => n,
        Err(_) => {
            println!("you didn't insert a valid number");
            return;
        }
    };

    println!("{}", number)
 
}

fn menu(){
    println!("Menu calculator");
    println!("1) addiction");
    println!("2) subtraction");
    println!("3) divition");
    println!("4) moltiplication");
    println!("Choice: ");
}