mod degrees;

use degrees::Degrees;
use dialoguer::{Select, Input};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const CHOICES: [&str; 2] = ["Fahrenheit", "Celsius"];
    let choice = Select::new()
        .with_prompt("Select the unit of the temperature")
        .items(CHOICES)
        .default(0)
        .report(true)
        .interact()?;
    let degrees: i32 = Input::new()
        .with_prompt("Enter degrees")
        .report(true)
        .interact()?;
    match CHOICES[choice] {
        "Fahrenheit" => Degrees::Fahrenheit(degrees).print(),
        "Celsius" => Degrees::Celsius(degrees).print(),
        _ => unreachable!(),
    }
    Ok(())
}

