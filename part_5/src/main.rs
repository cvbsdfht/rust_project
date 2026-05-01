/*
Define a `color_to_number` function that accepts a 'color'
parameter (a string). Use if, else if, and else
statements to return a corresponding numeric value based
on the following rules:
1. If the color is "red", return 1.
2. If the color is "green", return 2.
3. If the color is "blue", return 3.
4. If the color is any other string, return 0.

Refactor the function above to use the `match` statement
instead of if, else if, and else.

Define a `factorial` function that calculates the
factorial of a number. The factorial is the product
of multiplying a number by every incremental
number leading up to it, starting from 1.

Examples:
The factorial of 5 is 5 * 4 * 3 * 2 * 1 = 120
factorial(5) should return 120.

The factorial of 4 is 4 * 3 * 2 * 1 = 24
factorial(4) should return 24.

Implement two solutions/functions for the problem.
The first solution should not use recursion.
The second solution should use recursion.
*/

fn main() {
    let color = "green";

    println!("color from 1: {}", color_to_number_1(color));
    println!("color from 2: {}", color_to_number_2(color));

    let number = 4;

    println!("factorial from 1: {}", factorial_1(number));
    println!("factorial from 2: {}", factorial_2(number));
}

fn color_to_number_1(color: &str) -> i32 {
    if color == "red" {
        1
    } else if color == "green" {
        2
    } else if color == "blue" {
        3
    } else {
        0
    }
}

fn color_to_number_2(color: &str) -> i32 {
    match color {
        "red" => 1,
        "green" => 2,
        "blue" => 3,
        _ => 0,
    }
}

fn factorial_1(number: i32) -> i32 {
    let mut result = number;
    let mut value = number - 1;

    while value > 0 {
        result *= value;
        value -= 1;
    }

    return result;
}

fn factorial_2(number: i32) -> i32 {
    if number == 1 {
        return 1;
    }

    return number * factorial_2(number - 1);
}
