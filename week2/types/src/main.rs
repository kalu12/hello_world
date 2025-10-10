fn main() {
    let decimal = 92_222;
    let hex = 0xff;
    let octal = 0o77;
    let binary = 0b1111_0000;
    let byte = b'A';    

    println!("Integer examples");
    println!("Decimal: {}", decimal);
    println!("Hex: {}", hex);
    println!("Octal: {}", octal);
    println!("Binary: {}", binary);
    println!("Byte: {}", byte);

    let x = 1.0; //default
    let y: f32 = 5.0;
    
    println!("x: {}, y: {}", x, y);

    let statement_1 = true;
    let statement_2 = false;
    println!("Boolean examples:");
    println!("AND: {}", statement_1 && statement_2);
    println!("OR: {}", statement_1 || statement_2);
    println!("NOT: {}", !statement_1);

    let word = "various!";
    let emoji = '🚀';
     println!("word: {word}, emoji: {emoji}");
}
