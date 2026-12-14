fn main() {
    let mut text = String::from("rust");
    let view = text.as_str();
    text.push('!');
    println!("{view}");
}
