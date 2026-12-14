fn inspect(value: String) {
    println!("{value}");
}

fn main() {
    let text = String::from("rust");
    inspect(text);
    println!("{text}");
}
