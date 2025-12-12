struct Greeter {
    greeting: String,
}

impl Greeter {
    // A constructor method
    fn new(msg: &str) -> Greeter {
        Greeter {
            greeting: msg.to_string(),
        }
    }

    // A method taking a reference to self
    fn greet(&self, name: &str) {
        println!("{}, {}!", self.greeting, name);
    }
}

fn main() {
    let hello = Greeter::new("Hello");
    hello.greet("World");

    // Ownership example:
    let my_string = String::from("Rust is cool");
    take_ownership(my_string);
    // println!("{}", my_string); // This would crash because ownership moved!
}

fn take_ownership(s: String) {
    println!("I now own this string: {}", s);
}
