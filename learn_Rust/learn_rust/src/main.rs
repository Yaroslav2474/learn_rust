fn main() {
    // let x =math_arguments_and_right_create_func(10, 22);

    // println!("{}",x)

    // if_and_range();

    struct_and_method();

}

fn struct_and_method() {
    struct User {
        name: String,
        active: bool,
    }

    impl User {
        fn new(name: String) -> Self {
            Self { name, active: true }
        }

        fn deactivate(&mut self) {
            self.active = false;
        }
    }

    let mut user = User::new(String::from("Yarik"));
    println!("Name: {}, active: {}", user.name, user.active);

    user.deactivate();
    println!("After deactivate: {}", user.active)

}

// fn if_and_range(){

//     let score = 25;

//     let status = if score > 50 { 
//         "pass" 
//     } else { 
//         "fail" 
//     };

//     println!("{}", status);

//     loop { break; } //loop = for {} in Golang or while True in Python

//     let mut x = 0;

//     while  x < 10 {
//         x += 1;
//         println!("{}", x)
//     }

//     for item in vec![1,2,3] {
//         println!("{}", item);
//     }
// }

// fn math_arguments_and_right_create_func(a: i32, b: i32) -> i32{
//     a + b
// }

// fn first_programm() {
    // In general, the `{}` will be automatically replaced with any
    // arguments. These will be stringified.
    // println!("{} days", 31);

    // // Positional arguments can be used. Specifying an integer inside `{}`
    // // determines which additional argument will be replaced. Arguments start
    // // at 0 immediately after the format string.
    // println!("{0}, this is {1}. {1}, this is {0}", "Alice", "Bob");

    // // As can named arguments.
    // println!("{subject} {verb} {object}",
    //          object="the lazy dog",
    //          subject="the quick brown fox",
    //          verb="jumps over");

    // // Different formatting can be invoked by specifying the format character
    // // after a `:`.
    // println!("Base 10:               {}",   69420); // 69420
    // println!("Base 2 (binary):       {:b}", 69420); // 10000111100101100
    // println!("Base 8 (octal):        {:o}", 69420); // 207454
    // println!("Base 16 (hexadecimal): {:x}", 69420); // 10f2c

    // // You can right-justify text with a specified width. This will
    // // output "    1". (Four white spaces and a "1", for a total width of 5.)
    // println!("{number:>5}", number=1); 
// }