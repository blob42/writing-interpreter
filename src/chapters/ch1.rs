/* ch1(lexing).  first step - lexing following monkey code:

    let five = 5;
    let ten = 10;

    let add = fn(x, y) {
        x + y;
    };

    let result = add(five, ten);

- Define tokens the lexter will output (to parser)
*/

use writing_interpreter::lexer::Lexer;


fn main() {
    // let i = TokenKind::Integer(1);
    // let o = TokenKind::Operator(operators::DIV);
    // println!("Hello, world! {:?}", i);
    // println!("Hello, world! {}", o);
    let input = "hello";
    let mut lex = Lexer::new(input);
    let tok = lex.next_token().unwrap();
    println!("{tok:?}");
}
