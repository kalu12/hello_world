fn main() {
    let my_age = 25;
    println!("My age is: {}", my_age);

    let mut favourite_number = 15;
    println!("My favourite number is: {}", favourite_number);

    favourite_number = 7;
     println!("My modified favourite number is: {}", favourite_number);

    let s = String::from("test");
    println!("string is {}", s);
    let s = s.len();
    println!("length is: {}", s);
}
