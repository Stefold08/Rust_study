use std::io::{self, Write};

fn main() {
    loop {
        menu();

        let mut scelta = String::new();
        io::stdin()
            .read_line(&mut scelta)
            .expect("Error to read the line");

        let number: i32 = match scelta.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("you didn't insert a valid number");
                continue;
            }
        };

        match number {
            1 => {
                println!("addition function");
                addiction();
            }
            2 => {
                println!("subtraction function");
                subtraction();
            }
            3 => {
                println!("division function");
                divition();
            }
            4 => {
                println!("multiplication function");
                moltiplication();
            }
            5 => {
                println!("percent function");
                percent();
            }
            6 => {
                println!("distance function");
                point();
            }
            7 =>{
                println!("Average of some number");
                average();
            }
            0 => {
                println!("Good bye");
                break;
            }
            _ => println!("invalid choice, try again"),
        }

        println!();
    }
}

fn menu(){
    println!("====== Menu Calculator ======");
    println!("= 1) Addiction              =");
    println!("= 2) Subtraction            =");
    println!("= 3) Divition               =");
    println!("= 4) Moltiplication         =");
    println!("= 5) percent of a value     =");
    println!("= 6) distance of two point  =");
    println!("= 7) average                =");
    println!("=============================");
    println!("= 0) Quit                   =");
    println!("=============================");
    println!("Choice: ");
}

fn addiction(){
    print!("insert how many number you whant to operate: ");
    let mut many = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut many)
        .expect("Error to read the line");
    let many1: i32 = many.trim().parse().expect("Please insert a valid number");

    let mut total: i32 = 0;

    for _i in 1 .. many1 + 1{

        print!("insert the number: ");
        let mut x = String::new();
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut x)
            .expect("Error to reed the line");
        let num: i32 = x.trim().parse().expect("Please insert a valid number");
        total += num;
    }
    
    println!("the addiction of the number is: {}", total);

}

fn subtraction(){
    print!("insert how many numbers you want to operate: ");
    let mut many = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut many)
        .expect("Error to read the line");
    let many1: i32 = many.trim().parse().expect("Please insert a valid number");

    print!("insert the first number: ");
    let mut x = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut x)
        .expect("Error to read the line");
    let mut total: i32 = x.trim().parse().expect("Please insert a valid number");

    for _ in 1 .. many1 + 1{
        print!("insert a number to subtract: ");
        let mut y = String::new();
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut y)
            .expect("Error to read the line");

        let num: i32 = y.trim().parse().expect("Please insert a valid number");
        total -= num;
    }

    println!("the total of the operation is: {}", total);
}

fn divition() {
    let num1 = read_number("insert the first number: ");
    let num2 = read_number("insert the second number: ");

    if num2 == 0.0 {
        println!("you can't divide by zero!");
        return;
    }

    let total = num1 / num2;
    println!("the total of the operation is: {}", total);
}

fn moltiplication(){
    print!("insert how many numbers you want to operate: ");
    let mut many = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut many)
        .expect("Error to read the line");
    let many1: i32 = many.trim().parse().expect("Please insert a valid number");

    print!("insert the first number: ");
    let mut x = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut x)
        .expect("Error to read the line");
    let mut total: i32 = x.trim().parse().expect("Please insert a valid number");

    for _i in 1 .. many1{
        print!("insert the number to moltiplicate: ");
        let mut y = String::new();
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut y)
            .expect("Error to read the line");
        let num: i32 = y.trim().parse().expect("Please insert a valid number");
        total *= num;
    }

    println!("tThe total of the operation is: {}", total);
}

fn percent(){
    let x1 = read_number("Insert the first number: ");
    let y1 = read_number("insert the percent(whitout the % simble): ");

    let pct = (x1 * y1) / 100.0;
    println!("{}% of {} is {}", y1, x1, pct);
}

fn point() {
    let xx1 = read_number("Insert the x of the first point: ");
    let yy1 = read_number("Insert the y of the first point: ");
    let x2 = read_number("Insert the x of the second point: ");
    let y2 = read_number("Insert the y of the second point: ");

    let dx = x2 - xx1;
    let dy = y2 - yy1;

    let first = dx.powi(2);
    let second = dy.powi(2);

    let tot = first + second;

    let distanza = tot.sqrt();

    println!("the distance of the two points is: {}", distanza);
}

fn average(){
    let mut numeri = Vec::new();

    while let Some(n) = read_num_or_stop("Insert the number, or press 'q' to stop:") {
        numeri.push(n);
    }
    
    let media = numeri.iter().sum::<f64>() / numeri.len() as f64;
    println!("the average is: {}", media);
}

fn read_number(message: &str) -> f64 {
    print!("{}", message);
    io::stdout().flush().unwrap();

    let mut text = String::new();
    io::stdin()
        .read_line(&mut text)
        .expect("Error to read the line");

    text.trim().parse().expect("Please insert a valid number")
}

fn read_num_or_stop(message: &str) -> Option<f64> {
    print!("{}", message);
    io::stdout().flush().unwrap();

    let mut text = String::new();
    io::stdin()
        .read_line(&mut text)
        .expect("IO error");

    if text.trim().chars().next() == Some('q') { None }
    else { Some(text.trim().parse().expect("Invalid number")) }
}