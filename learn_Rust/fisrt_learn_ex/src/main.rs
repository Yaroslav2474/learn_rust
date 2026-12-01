enum Operation {
        Add(f64, f64),
        Subtract(f64, f64),
        Multiply(f64, f64),
        Divide(f64, f64),
}

fn calculate(op: Operation) -> Result<f64, String> {
    match op{
        Operation::Add(a, b ) => Ok(a + b),
        Operation::Divide(a, b ) => {
            if b == 0.0 {
                Err(String::from("Divide to zero"))
            } else {
                Ok(a / b)
            }

        }

        Operation::Multiply(a, b ) => Ok(a*b),
        Operation::Subtract(a, b) => Ok( a - b)

    }
}

fn main() {
    let op = Operation::Divide(10.0, 0.0);
    let res = calculate(op);

    println!("{:?}", res);
    println!("{:?}", calculate(Operation::Multiply(5.0, 24.0)));
    println!("{:?}", calculate(Operation::Add(5.0, 24.0)));
    println!("{:?}", calculate(Operation::Subtract(5.0, 24.0)));
}
