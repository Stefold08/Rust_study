use std::io::{self, Write};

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

   if number == 1{
    addiction();
   }else if number == 0{
    
   }
 
}

fn menu(){
    println!("Menu calculator");
    println!("1) addiction");
    println!("2) subtraction");
    println!("3) divition");
    println!("4) moltiplication");
    println!("Choice: ");
}

fn addiction(){
    print!("insert the first number to be addictioned: ");
    let mut x = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut x)
        .expect("Error to reed the line");
    print!("insert the second number to be addioctionated to the second: ");
    let mut y = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut y)
        .expect("Error to reed the line");

    let num1: i32 = x.trim().parse().expect("Please insert a valid number");
    let num2: i32 = y.trim().parse().expect("Please insert a valid number");

    let total = num1 + num2;

    println!("the addiction of the two number is: {}", total);
}