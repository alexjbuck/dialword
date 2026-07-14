#[derive(Debug)]
#[non_exhaustive]
enum Error {
    InvalidCharacter(char),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidCharacter(c) => write!(f, "Invalid character: {}", c),
        }
    }
}

impl std::error::Error for Error {}

type Result<T> = std::result::Result<T, Error>;

fn main() -> Result<()> {
    let input: String = std::env::args().skip(1).collect();
    let numbers = map_to_dial(&input)?;
    // println!("{numbers}");
    print_in_pairs(&numbers);
    Ok(())
}

fn print_in_pairs(value: &str) {
    for (i, c) in value.chars().enumerate() {
        if i > 0 && i % 2 == 0 {
            print!(" ");
        }
        print!("{}", c);
    }
}

fn map_to_dial(value: &str) -> Result<String> {
    value
        .chars()
        .map(|c| match c.to_ascii_lowercase() {
            'a'..='c' => Ok('2'),
            'd'..='f' => Ok('3'),
            'g'..='i' => Ok('4'),
            'j'..='l' => Ok('5'),
            'm'..='o' => Ok('6'),
            'p'..='s' => Ok('7'),
            't'..='v' => Ok('8'),
            'w'..='z' => Ok('9'),
            c => Err(Error::InvalidCharacter(c)),
        })
        .collect()
}
