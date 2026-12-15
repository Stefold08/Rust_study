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
        println!("addiction function");
        addiction();
    }else if number == 2{
        println!("subtraction function");
        subtraction();
    }else if number == 3{
        println!("divition function");
        divition();
    }else if number == 4{
        println!("moltiplication function");
        moltiplication();
    }else if number == 5{
        println!("percent function");
        percent();
    }else if number == 6{
        point();
    }else if number == 0{
        println!("Good bye");
        return;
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

fn divition(){
    print!("insert the first number: ");
    let mut x = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut x)
        .expect("Error to read the line");
    print!("insert the second value: ");
    let mut y = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut y)
        .expect("Error to read the line");

    let num1: i32 = x.trim().parse().expect("Please insert a valid number");
    let num2: i32 = y.trim().parse().expect("Please insert a valid number");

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
    print!("insert the first number: ");
    let mut x = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut x)
        .expect("Error to read the line");
    let x1: f64 = x.trim().parse().expect("Please insert a valid number");

    print!("insert the percent(whitout the % simble)");
    let mut y = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut y)
        .expect("Error to read the line");
    let y1: f64 = y.trim().parse().expect("Please insert a valid number");

    if y1 == 0.0{
        println!("the number can't be 0!!");
    }else{
        let pct = (x1 * y1) / 100.0;
        println!("{}% is the percentege of {}", pct, x1);
    }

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

fn read_number(message: &str) -> f64{
    print!("{}", message);
    io::stdout().flush().unwrap();

    let mut text = String::new();
    io::stdin()
        .read_line(&mut text)
        .expect("Error to read the line");

    text.trim().parse().expect("Please insert a valid number")
}