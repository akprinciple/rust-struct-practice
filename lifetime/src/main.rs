fn main() {
    let string1 = "Hello, world!";
    let string2 = "Hi there!";
    println!("{}", longest(string1, string2));
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}