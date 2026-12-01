use std::collections::HashMap;
use std::fs;
use std::process::Command;

// ==========================================
// 1. LEXER (Análise Léxica)
// ==========================================
#[derive(Debug, Clone, PartialEq)]
enum Token {
    Integer,
    Return,
    Identifier(String),
    Number(i32),
    LeftParentheses,
    RightParentheses,
    LeftBrace,
    RightBrace,
    Assign,
    Plus,
    Asterisk,
    Semicolon,
    Eof,
}

fn lexer(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut characters = input.chars().peekable();

    while let Some(&character) = characters.peek() {
        match character {
            ' ' | '\t' | '\n' | '\r' => {
                characters.next();
            }
            '(' => {
                characters.next();
                tokens.push(Token::LeftParentheses);
            }
            ')' => {
                characters.next();
                tokens.push(Token::RightParentheses);
            }
            '{' => {
                characters.next();
                tokens.push(Token::LeftBrace);
            }
            '}' => {
                characters.next();
                tokens.push(Token::RightBrace);
            }
            '=' => {
                characters.next();
                tokens.push(Token::Assign);
            }
            '+' => {
                characters.next();
                tokens.push(Token::Plus);
            }
            '*' => {
                characters.next();
                tokens.push(Token::Asterisk);
            }
            ';' => {
                characters.next();
                tokens.push(Token::Semicolon);
            }
            '0'..='9' => {
                let mut number = String::new();
                while let Some(&digit) = characters.peek() {
                    if digit.is_ascii_digit() {
                        number.push(digit);
                        characters.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Number(number.parse().unwrap()));
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let mut identifier = String::new();
                while let Some(&character) = characters.peek() {
                    if character.is_ascii_alphanumeric() || character == '_' {
                        identifier.push(character);
                        characters.next();
                    } else {
                        break;
                    }
                }
                match identifier.as_str() {
                    "int" => tokens.push(Token::Integer),
                    "return" => tokens.push(Token::Return),
                    _ => tokens.push(Token::Identifier(identifier)),
                }
            }
            _ => panic!("Caractere inesperado: {}", character),
        }
    }
    tokens.push(Token::Eof);
    tokens
}

// ==========================================
// 2. PARSER E AST (Análise Sintática)
// ==========================================

#[derive(Debug)]
enum Expression {
    Number(i32),
    Variable(String),
    Binary {
        operator: char,
        left: Box<Expression>,
        right: Box<Expression>,
    },
}

#[derive(Debug)]
enum Statement {
    VariableDeclaration { name: String, init: Expression },
    Return(Expression),
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

#[derive(Debug)]
struct Function {
    name: String,
    body: Vec<Statement>,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn consume(&mut self) -> Token {
        let token = self.tokens[self.position].clone();
        self.position += 1;
        token
    }

    fn expect(&mut self, expected: Token) {
        let token = self.consume();
        assert_eq!(
            token, expected,
            "Esperado {:?}, encontrado {:?}",
            expected, token
        );
    }

    fn parse_function(&mut self) -> Function {
        self.expect(Token::Integer);
        let name = match self.consume() {
            Token::Identifier(string) => string,
            token => panic!("Esperado nome da função, encontrado {:?}", token),
        };
        self.expect(Token::LeftParentheses);
        self.expect(Token::RightParentheses);
        self.expect(Token::LeftBrace);

        let mut body = Vec::new();
        while *self.peek() != Token::RightBrace {
            body.push(self.parse_statement());
        }
        self.expect(Token::RightBrace);
        Function { name, body }
    }

    fn parse_statement(&mut self) -> Statement {
        match self.peek() {
            Token::Integer => {
                self.consume();
                let name = match self.consume() {
                    Token::Identifier(string) => string,
                    token => panic!("Esperado identificador, encontrado {:?}", token),
                };
                self.expect(Token::Assign);
                let init = self.parse_expression();
                self.expect(Token::Semicolon);
                Statement::VariableDeclaration { name, init }
            }
            Token::Return => {
                self.consume();
                let expression = self.parse_expression();
                self.expect(Token::Semicolon);
                Statement::Return(expression)
            }
            token => panic!("Comando inesperado: {:?}", token),
        }
    }

    // Precedência: Soma (+)
    fn parse_expression(&mut self) -> Expression {
        let mut left = self.parse_term();
        while *self.peek() == Token::Plus {
            self.consume();
            let right = self.parse_term();
            left = Expression::Binary {
                operator: '+',
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        left
    }

    // Precedência: Multiplicação (*)
    fn parse_term(&mut self) -> Expression {
        let mut left = self.parse_primary();
        while *self.peek() == Token::Asterisk {
            self.consume();
            let right = self.parse_primary();
            left = Expression::Binary {
                operator: '*',
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        left
    }

    fn parse_primary(&mut self) -> Expression {
        match self.consume() {
            Token::Number(number) => Expression::Number(number),
            Token::Identifier(string) => Expression::Variable(string),
            token => panic!("Expressão primária inválida: {:?}", token),
        }
    }
}

// ==========================================
// 3 & 4. SEMÂNTICA E IR (Three-Address Code)
// ==========================================
#[derive(Debug)]
enum Operand {
    Imm(i32),
    Temp(i32),
    Var(String),
}

#[derive(Debug)]
enum IrInstr {
    Add {
        dst: i32,
        lhs: Operand,
        rhs: Operand,
    },
    Mul {
        dst: i32,
        lhs: Operand,
        rhs: Operand,
    },
    StoreVar {
        name: String,
        src: Operand,
    },
    Ret(Operand),
}

struct IrGenerator {
    symbols: HashMap<String, i32>, // Nome -> Offset na pilha
    stack_offset: i32,
    instrs: Vec<IrInstr>,
}

impl IrGenerator {
    fn new() -> Self {
        Self {
            symbols: HashMap::new(),
            stack_offset: 0,
            instrs: Vec::new(),
        }
    }

    fn new_temp(&mut self) -> i32 {
        self.stack_offset -= 4;
        self.stack_offset
    }

    fn lower_function(&mut self, func: &Function) {
        for stmt in &func.body {
            match stmt {
                Statement::VariableDeclaration { name, init } => {
                    let val = self.lower_expr(init);
                    // Análise Semântica: aloca espaço na pilha
                    self.stack_offset -= 4;
                    self.symbols.insert(name.clone(), self.stack_offset);
                    self.instrs.push(IrInstr::StoreVar {
                        name: name.clone(),
                        src: val,
                    });
                }
                Statement::Return(expr) => {
                    let val = self.lower_expr(expr);
                    self.instrs.push(IrInstr::Ret(val));
                }
            }
        }
    }

    fn lower_expr(&mut self, expr: &Expression) -> Operand {
        match expr {
            Expression::Number(n) => Operand::Imm(*n),
            Expression::Variable(name) => {
                // Validação Semântica: variável foi declarada?
                if !self.symbols.contains_key(name) {
                    panic!("Erro Semântico: variável '{}' não declarada!", name);
                }
                Operand::Var(name.clone())
            }
            Expression::Binary {
                operator,
                left,
                right,
            } => {
                let lhs = self.lower_expr(left);
                let rhs = self.lower_expr(right);
                let dst = self.new_temp();
                match operator {
                    '+' => self.instrs.push(IrInstr::Add { dst, lhs, rhs }),
                    '*' => self.instrs.push(IrInstr::Mul { dst, lhs, rhs }),
                    _ => unreachable!(),
                }
                Operand::Temp(dst)
            }
        }
    }
}

// ==========================================
// 5. CODEGEN (Assembly x86-64 AT&T Syntax)
// ==========================================
fn generate_x86_64(func_name: &str, ir: &IrGenerator) -> String {
    let mut asm = String::new();
    asm.push_str(&format!(".globl {}\n", func_name));
    asm.push_str(&format!("{}:\n", func_name));
    asm.push_str("    pushq %rbp\n");
    asm.push_str("    movq %rsp, %rbp\n");

    let total_bytes = ir.stack_offset.abs();
    let aligned_stack = (total_bytes + 15) & !15;
    asm.push_str(&format!("    subq ${}, %rsp\n\n", aligned_stack));

    let load_op = |operator: &Operand, reg: &str, out: &mut String| match operator {
        Operand::Imm(n) => out.push_str(&format!("    movl ${}, {}\n", n, reg)),
        Operand::Temp(offset) => {
            out.push_str(&format!("    movl {}(%rbp), {}\n", offset, reg));
        }
        Operand::Var(name) => {
            let offset = ir.symbols[name];
            out.push_str(&format!("    movl {}(%rbp), {}\n", offset, reg));
        }
    };

    for instr in &ir.instrs {
        match instr {
            IrInstr::Add { dst, lhs, rhs } => {
                load_op(lhs, "%eax", &mut asm);
                load_op(rhs, "%ecx", &mut asm);
                asm.push_str("    addl %ecx, %eax\n");
                asm.push_str(&format!("    movl %eax, {}(%rbp)\n", dst));
            }
            IrInstr::Mul { dst, lhs, rhs } => {
                load_op(lhs, "%eax", &mut asm);
                load_op(rhs, "%ecx", &mut asm);
                asm.push_str("    imull %ecx, %eax\n");
                asm.push_str(&format!("    movl %eax, {}(%rbp)\n", dst));
            }
            IrInstr::StoreVar { name, src } => {
                load_op(src, "%eax", &mut asm);
                let var_offset = ir.symbols[name];
                asm.push_str(&format!("    movl %eax, {}(%rbp)\n", var_offset));
            }
            IrInstr::Ret(operator) => {
                load_op(operator, "%eax", &mut asm);
                asm.push_str("    movq %rbp, %rsp\n");
                asm.push_str("    popq %rbp\n");
                asm.push_str("    ret\n");
            }
        }
    }

    asm.push_str("\n.section .note.GNU-stack,\"\",@progbits\n");
    asm
}

// ==========================================
// 6. DRIVER (Orquestra e invoca o GCC)
// ==========================================
fn main() {
    let source_code = r#"
int main() {
    int x = 10;
    int y = 10;
    return x * y + 10;
}
"#;
    println!("1. Código Fonte:\n{}", source_code.trim());
    let tokens = lexer(source_code);
    println!("\n2. Tokens:\n{:?}", tokens);
    let mut parser = Parser::new(tokens);
    let abstract_syntatic_tree = parser.parse_function();
    println!("\n3. AST:\n{:#?}", abstract_syntatic_tree);
    let mut ir_gen = IrGenerator::new();
    ir_gen.lower_function(&abstract_syntatic_tree);
    println!("\n4. IR (Three-Address Code):\n{:#?}", ir_gen.instrs);
    let assembly = generate_x86_64(&abstract_syntatic_tree.name, &ir_gen);
    println!("\n5. Assembly x86-64 Gerado:\n{}", assembly);
    fs::write("out.s", &assembly).expect("Falha ao escrever out.s");
    let status = Command::new("gcc")
        .args(["out.s", "-o", "app"])
        .status()
        .expect("Falha ao invocar gcc. Instale com: sudo pacman -S gcc");
    assert!(status.success(), "Erro na compilação do Assembly");
    println!("6. Binário './app' gerado com sucesso!");
}
