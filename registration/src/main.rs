fn main() {
    let mut x = 1;
    let mut sum: i64 = 0;

    while x < 749000 {
        if (x * x) % 2 != 0 {
            sum += x * x;
        }
        x += 2;
    }

    println!("{}", sum);
}
