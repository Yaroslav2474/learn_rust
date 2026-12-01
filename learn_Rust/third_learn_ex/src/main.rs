
fn append_world(s: &mut String) {

    s.push_str(", world!");

}

fn consume_and_const(s: String) -> usize {

    println!("Inside consume_and_const {}", s);
    s.len()
}

fn main() {

    let mut text = String::from("Hello");

    append_world(&mut text);
    println!("After append_world {}", text);

    let bytes_len = consume_and_const(text);
    println!("Lenght in bytes {}", bytes_len);

}
