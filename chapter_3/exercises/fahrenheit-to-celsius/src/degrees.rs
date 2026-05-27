pub enum Degrees {
    Fahrenheit(i32),
    Celsius(i32),
}

impl Degrees {
    pub fn fahrenheit(&self) -> i32 {
        match *self {
            Degrees::Fahrenheit(f) => f,
            Degrees::Celsius(c) => c * 9 / 5 + 32,
        }
    }

    pub fn celsius(&self) -> i32 {
        match *self {
            Degrees::Fahrenheit(f) => (f - 32) / 5 * 9,
            Degrees::Celsius(c) => c,
        }
    }

    pub fn print(&self) {
        println!(
            "The temperature is {}°F, which is {}°C.",
            self.fahrenheit(),
            self.celsius()
        );
    }
}
