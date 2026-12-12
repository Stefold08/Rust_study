fn main() {
    cicle();
}

fn cicle(){
    let x = 10;
    println!("printing numer from 1 to {x}");
    for i in 1 .. x{
        println!("{i}");
    }
    println!("{}", x );
}