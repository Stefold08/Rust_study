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
                println!("Invalid Input");
                continue;
            }
        };

        match number {
            1 => {
                println!("Adding");
                addiction();
            }
            2 => {
                println!("subtraction");
                subtraction();
            }
            3 => {
                println!("division");
                divition();
            }
            4 => {
                println!("multiplication");
                moltiplication();
            }
            5 => {
                println!("percent of a number");
                percent();
            }
            6 => {
                println!("distance of two point of Cartesian plane ");
                point();
            }
            7 =>{
                println!("Average of number");
                average();
            }
            8 =>{
                println!("Eqation of second grade");
                equation();
            }
            9 =>{
                println!("Law of cosines");
                cosines();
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
    println!("= 8) eqation of 2° grade    =");
    println!("= 9) law of cosines.        =");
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

fn equation(){
    let a = read_number("Insert the A of the eqation: ");
    let b = read_number("Insert the B of the eqation: ");
    let c = read_number("Insert the C of the eqation: ");

    let delta = b * b - 4.0 * a * c;

    if delta < 0.0 || delta == 0.0{
        println!("the eqation is invalid.");
    }else{
        let sqrt = delta.sqrt();
        let x1 = (-b - sqrt) / (2.0 * a);
        let x2 = (-b + sqrt) / (2.0 * a);
        Some((x1, x2));
    }
}

fn cosines(){
    let a = read_number("Isert the first value: ");
    let b = read_number("Insert the second value");
    let angle_degrees = read_number("Insert the angle degrees: ");
    let c = (a.powi(2) + b.powi(2) - 2.0 * a * b * angle_degrees.to_radians().cos()).sqrt();
    println!("side C is: {}", c);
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