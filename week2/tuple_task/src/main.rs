fn main() {
     let tup: (i32, f64, u8) = (500, 6.4, 1);
    
    println!("The tuple is: ({}, {}, {})", tup.0, tup.1, tup.2);

    let (x, y, z) = tup; 

    println!("The value of y is: {}", y);

    let x_f = x as f64;
    let y_f = y;
    let z_f = z as f64;

    let sum = x_f + y_f + z_f;
    let average = sum / 3.0;
    let product = x_f * y_f * z_f;

    println!("Sum: {}", sum);
    println!("Average: {}", average);
    println!("Product: {}", product);
}
