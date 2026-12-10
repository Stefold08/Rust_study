fn main(){
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of this x in this part is: {x}");
    }

    println!("The value of x is: {x}");
}