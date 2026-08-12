use std::env;

enum OperationKind {
    Add,
    Sub,
    Mul,
    Div,
}

fn main() {
    // get args
    let args: Vec<String> = env::args().collect();

    // args check
    let [.., arg1, arg2, arg3] = args.as_slice() else {
        println!("usage: hcalc <hex value> <operator> <hex value>");
        std::process::exit(1)
    };

    let operand1 = i64::from_str_radix(
        arg1.strip_prefix("0x").expect("Failed to strip prefix:0x"),
        16,
    )
    .expect("Parse error");

    let operator = match arg2
        .chars()
        .next()
        .expect("Operator is only one character.")
    {
        '+' => OperationKind::Add,
        '-' => OperationKind::Sub,
        'x' => OperationKind::Mul,
        '/' => OperationKind::Div,
        _ => {
            println!("Please use one of these: '+','-','x','/'");
            std::process::exit(1)
        }
    };

    let operand2 = i64::from_str_radix(
        arg3.strip_prefix("0x").expect("Failed to strip prefix:0x"),
        16,
    )
    .expect("Parse error");

    let result = match operator {
        OperationKind::Add => operand1 + operand2,
        OperationKind::Sub => operand1 - operand2,
        OperationKind::Mul => operand1 * operand2,
        OperationKind::Div => operand1 / operand2,
    };

    println!("Result: 0x{:x}", result);
}
