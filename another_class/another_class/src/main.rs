fn main() {
    println!("Hello, world!");

    another_class();

    function_matematic(5);

    measurement(5, 'h');

    addiction(12, 5);
}

fn another_class(){
    println!("World, Hello!");
}

fn function_matematic(x: i32){
    println!("The value of x is {x}");
}

fn measurement(value: i32, unit_label: char){
    println!("The measurement is: {value}{unit_label}");
}

fn addiction(x: i32, y: i32){
    let tot = x + y;
    println!("the addiction of the two number is: {tot}")
}