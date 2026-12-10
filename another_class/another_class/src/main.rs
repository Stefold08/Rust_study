fn main() {
    println!("Hello, world!");

    another_class();

    function_matematic(5);

    measurement(5, 'h');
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
