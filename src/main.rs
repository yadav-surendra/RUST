fn main() {
    println!("Hello, world!");

    //let x: i8 = 1000; // This will cause a compile-time error because 1000 is out of range for i8
    let x: i8 = 10;
    println!("The value of x is: {}", x);

    for i in 0..5 {
        println!("The value of i is: {}", i);
    }

    let is_male = true;
    println!("Is the person male? {}", is_male);

    let name = "Alice";

    if(name == "Alice" && is_male) {
        println!("Hello,Alice!. Welcome to the male club!");
    } else {
        println!("you can't enter the male club!");
    }
}

