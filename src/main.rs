use std::io;

fn main() {
    print!("welcome to the temperature converter! \n");
loop{
    println!("options: \n 1. celsius to fahrenheit \n 2. fahrenheit to celsius");
    println!("please enter what option you want to use: ");

    let mut option = String::new();

    io::stdin()
        .read_line(&mut option)
        .expect("failed to read line");

    if option.trim() == "1" {
        print!("please enter the temperature in celsius: \n");
        let mut celsius = String::new();

        io::stdin().read_line(&mut celsius)
            .expect("failed to read line");

        let celsius: f64 = match celsius.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
        println!("the temperature in fahrenheit is: {}", fahrenheit);
    }else if option.trim() == "2" {
        println!("please enter the temperature in fahrenheit: ");
        let mut fahrenheit = String::new();

        io::stdin().read_line(&mut fahrenheit)
        .expect("failed to read line");

        let fahrenheit: f64 = match fahrenheit.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        let celsius = (fahrenheit - 32.0) * 5.0 / 9.0;
        println!("the temperature in celsius is: {}", celsius);
    } else {
        break;
    }
}
}

