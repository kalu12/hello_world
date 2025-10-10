fn main() {
    let students = [
        ("Jovan", 25, 4.0),
        ("Dragan", 32, 2.0),
        ("Luka", 25, 4.2),
    ];

    println!("{:<15} {:<3} {:<13}", "Name", "Age", "Grade Average");

    let mut total_grade = 0.0;
    let mut index = 0;

    for _ in 0..students.len() {
        let student = students[index];
        println!("{:<15} {:<3} {:<13}", student.0, student.1, student.2);
        total_grade += student.2;
        index += 1;
    }

    let average_grade = total_grade / students.len() as f64;
    println!("\nAverage grade: {:.2}", average_grade);
}
