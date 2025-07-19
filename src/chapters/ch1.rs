/* ch1(lexing).  first step - lexing following monkey code:

    let five = 5;
    let ten = 10;

    let add = fn(x, y) {
        x + y;
    };

    let result = add(five, ten);

- Define tokens the lexter will output (to parser)
*/

use writing_interpreter::token::{operators, Token};


fn main() {
    let i = Token::Integer(1);
    let o = Token::Operator(operators::DIV);
    println!("Hello, world! {:?}", i);
    println!("Hello, world! {}", o);
}
