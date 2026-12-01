use std::collections::HashMap;
use std::fs;
use std::process::Command;

// ==========================================
// 1. LEXER (Análise Léxica)
// ==========================================
#[derive(Debug, Clone, PartialEq)]
enum Token {
    Int,
    Return,
    Ident(String),
    Number(i32),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Assign,
    Plus,
    Star,
    Semicolon,
    Eof,
}

fn lex(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' | '\n' | '\r' => {
                chars.next();
            }
            '(' => {
                chars.next();
                tokens.push(Token::LParen);
            }
            ')' => {
                chars.next();
                tokens.push(Token::RParen);
            }
            '{' => {
                chars.next();
                tokens.push(Token::LBrace);
            }
            '}' => {
                chars.next();
                tokens.push(Token::RBrace);
            }
            '=' => {
                chars.next();
                tokens.push(Token::Assign);
            }
            '+' => {
                chars.next();
                tokens.push(Token::Plus);
            }
            '*' => {
                chars.next();
                tokens.push(Token::Star);
            }
            ';' => {
                chars.next();
                tokens.push(Token::Semicolon);
            }
            '0'..='9' => {
                let mut num = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() {
                        num.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Number(num.parse().unwrap()));
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let mut ident = String::new();
                while let Some(&ch) = chars.peek() {
                    if ch.is_ascii_alphanumeric() || ch == '_' {
                        ident.push(ch);
                        chars.next();
                    } else {
                        break;
                    }
                }
                match ident.as_str() {
                    "int" => tokens.push(Token::Int),
                    "return" => tokens.push(Token::Return),
                    _ => tokens.push(Token::Ident(ident)),
                }
            }
            _ => panic!("Caractere inesperado: {}", c),
        }
    }
    tokens.push(Token::Eof);
    tokens
}

// ==========================================
// 2. PARSER E AST (Análise Sintática)
// ==========================================
#[derive(Debug)]
enum Expr {
    Number(i32),
    Var(String),
    Binary {
        op: char,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

#[derive(Debug)]
enum Stmt {
    VarDecl { name: String, init: Expr },
    Return(Expr),
}

#[derive(Debug)]
struct Function {
    name: String,
    body: Vec<Stmt>,
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn consume(&mut self) -> Token {
        let tok = self.tokens[self.pos].clone();
        self.pos += 1;
        tok
    }

    fn expect(&mut self, expected: Token) {
        let tok = self.consume();
        assert_eq!(
            tok, expected,
            "Esperado {:?}, encontrado {:?}",
            expected, tok
        );
    }

    fn parse_function(&mut self) -> Function {
        self.expect(Token::Int);
        let name = match self.consume() {
            Token::Ident(s) => s,
            t => panic!("Esperado nome da função, encontrado {:?}", t),
        };
        self.expect(Token::LParen);
        self.expect(Token::RParen);
        self.expect(Token::LBrace);

        let mut body = Vec::new();
        while *self.peek() != Token::RBrace {
            body.push(self.parse_stmt());
        }
        self.expect(Token::RBrace);
        Function { name, body }
    }

    fn parse_stmt(&mut self) -> Stmt {
        match self.peek() {
            Token::Int => {
                self.consume();
                let name = match self.consume() {
                    Token::Ident(s) => s,
                    t => panic!("Esperado identificador, encontrado {:?}", t),
                };
                self.expect(Token::Assign);
                let init = self.parse_expr();
                self.expect(Token::Semicolon);
                Stmt::VarDecl { name, init }
            }
            Token::Return => {
                self.consume();
                let expr = self.parse_expr();
                self.expect(Token::Semicolon);
                Stmt::Return(expr)
            }
            t => panic!("Comando inesperado: {:?}", t),
        }
    }

    // Precedência: Soma (+)
    fn parse_expr(&mut self) -> Expr {
        let mut left = self.parse_term();
        while *self.peek() == Token::Plus {
            self.consume();
            let right = self.parse_term();
            left = Expr::Binary {
                op: '+',
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        left
    }

    // Precedência: Multiplicação (*)
    fn parse_term(&mut self) -> Expr {
        let mut left = self.parse_primary();
        while *self.peek() == Token::Star {
            self.consume();
            let right = self.parse_primary();
            left = Expr::Binary {
                op: '*',
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        left
    }

    fn parse_primary(&mut self) -> Expr {
        match self.consume() {
            Token::Number(n) => Expr::Number(n),
            Token::Ident(s) => Expr::Var(s),
            t => panic!("Expressão primária inválida: {:?}", t),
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
                Stmt::VarDecl { name, init } => {
                    let val = self.lower_expr(init);
                    // Análise Semântica: aloca espaço na pilha
                    self.stack_offset -= 4;
                    self.symbols.insert(name.clone(), self.stack_offset);
                    self.instrs.push(IrInstr::StoreVar {
                        name: name.clone(),
                        src: val,
                    });
                }
                Stmt::Return(expr) => {
                    let val = self.lower_expr(expr);
                    self.instrs.push(IrInstr::Ret(val));
                }
            }
        }
    }

    fn lower_expr(&mut self, expr: &Expr) -> Operand {
        match expr {
            Expr::Number(n) => Operand::Imm(*n),
            Expr::Var(name) => {
                // Validação Semântica: variável foi declarada?
                if !self.symbols.contains_key(name) {
                    panic!("Erro Semântico: variável '{}' não declarada!", name);
                }
                Operand::Var(name.clone())
            }
            Expr::Binary { op, left, right } => {
                let lhs = self.lower_expr(left);
                let rhs = self.lower_expr(right);
                let dst = self.new_temp();
                match op {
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

    let load_op = |op: &Operand, reg: &str, out: &mut String| match op {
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
            IrInstr::Ret(op) => {
                load_op(op, "%eax", &mut asm);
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
    let source = r#"
int main() {
    int x = 1;
    int y = 2;
    return x + y;
}
"#;
    println!("1. Código Fonte:\n{}", source.trim());
    let tokens = lex(source);
    println!("\n2. Tokens:\n{:?}", tokens);
    let mut parser = Parser::new(tokens);
    let ast = parser.parse_function();
    println!("\n3. AST:\n{:#?}", ast);
    let mut ir_gen = IrGenerator::new();
    ir_gen.lower_function(&ast);
    println!("\n4. IR (Three-Address Code):\n{:#?}", ir_gen.instrs);
    let assembly = generate_x86_64(&ast.name, &ir_gen);
    println!("\n5. Assembly x86-64 Gerado:\n{}", assembly);
    fs::write("out.s", &assembly).expect("Falha ao escrever out.s");
    let status = Command::new("gcc")
        .args(["out.s", "-o", "app"])
        .status()
        .expect("Falha ao invocar gcc. Instale com: sudo pacman -S gcc");
    assert!(status.success(), "Erro na compilação do Assembly");
    println!("6. Binário './app' gerado com sucesso!");
}
