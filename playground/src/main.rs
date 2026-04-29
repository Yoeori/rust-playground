#[test]
fn playground() {
    println!("Hello world, how are you doing?");
}

fn main() {
    println!("Hello, world!");

    // Create an list of numbers from 1 to 10
    // and print the sum of the numbers
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let sum: i32 = numbers.iter().sum();
    println!("The sum of the numbers from 1 to 10 is: {}", sum);
}
