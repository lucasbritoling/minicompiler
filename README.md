# Mini Compilador (C Subset → x86-64)

Um compilador didático completo, escrito em **Rust puro** (sem dependências externas), que traduz um subconjunto da linguagem C diretamente para **Assembly x86-64 (sintaxe AT&T)** e gera um executável nativo no Linux.

O objetivo deste projeto é demonstrar de forma transparente e visual todas as etapas fundamentais de um compilador moderno — desde a leitura do texto bruto até a execução na CPU.

---

## Arquitetura e Pipeline de Compilação

Ao executar o programa, ele imprime no terminal a transformação exata do código em cada estágio:

```text
Código Fonte (C)
      │
      ▼
1. Análise Léxica (Lexer) ──────────► Lista de Tokens
      │
      ▼
2. Análise Sintática (Parser) ──────► Árvore Sintática Abstrata (AST)
      │
      ▼
3. Semântica & IR ──────────────────► Código de Três Endereços (TAC)
      │
      ▼
4. Geração de Código (Codegen) ─────► Assembly x86-64 (out.s)
      │
      ▼
5. Montagem e Ligação (GCC) ────────► Binário Nativo (./app)
```

### Detalhamento das Etapas

1. **Lexer (`lex`):** Lê a string do código-fonte caractere por caractere, ignora espaços em branco e agrupa os símbolos em unidades léxicas (`Int`, `Return`, `Ident`, `Number`, operadores e pontuações).
2. **Parser (`Parser`):** Implementa um analisador sintático **recursivo descendente** que constrói a AST. A gramática separa somas (`parse_expr`) e multiplicações (`parse_term`) para garantir a precedência matemática correta (`*` antes de `+`).
3. **Análise Semântica e IR (`IrGenerator`):**
   * Verifica se as variáveis foram declaradas antes de serem usadas.
   * Mapeia cada variável e resultado intermediário para um deslocamento (*offset*) negativo relativo ao registrador base da pilha (`%rbp`).
   * Achata a árvore AST em uma sequência linear de **Three-Address Code** (`Add`, `Mul`, `StoreVar`, `Ret`).
4. **Codegen (`generate_x86_64`):** Traduz cada instrução da IR para instruções reais da arquitetura x86-64, gerenciando o prólogo/epílogo da função e alinhando o ponteiro da pilha (`%rsp`) em múltiplos de 16 bytes conforme a ABI System V AMD64.
5. **Driver (`main`):** Grava o Assembly gerado em `out.s` e invoca o `gcc` do sistema operacional para atuar como *Assembler* e *Linker*, produzindo o executável final `./app`.

---

## Pré-requisitos

* **Rust** (Cargo) instalado
* **GCC** instalado no Linux (para montar o arquivo `.s` e gerar o binário)
* Arquitetura **x86-64**

---

## Como Executar

1. Clone o repositório e entre na pasta do projeto:

   ```bash
   git clone <url-do-seu-repositorio>
   cd mini_compiler
   ```

2. Execute o compilador via Cargo (ele vai exibir todas as etapas internas e gerar o binário `./app`):

   ```bash
   cargo run
   ```

3. Rode o executável gerado e verifique o valor retornado pela função `main()` no código de saída do terminal:

   ```bash
   # Em Bash / Zsh:
   ./app; echo $?

   # Em Fish Shell:
   ./app; echo $status
   ```

---

## Exemplo de Entrada e Saída

**Entrada (embutida em `src/main.rs`):**

```c
int main() {
    int x = 10 + 5 * 2;
    return x + 22;
}
```

**Assembly x86-64 gerado (`out.s`):**

```asm
.globl main
main:
    pushq %rbp
    movq %rsp, %rbp
    subq $16, %rsp

    movl $5, %eax
    movl $2, %ecx
    imull %ecx, %eax
    movl %eax, -4(%rbp)
    movl $10, %eax
    movl -4(%rbp), %ecx
    addl %ecx, %eax
    movl %eax, -8(%rbp)
    movl -8(%rbp), %eax
    movl %eax, -12(%rbp)
    movl -12(%rbp), %eax
    movl $22, %ecx
    addl %ecx, %eax
    movl %eax, -16(%rbp)
    movl -16(%rbp), %eax
    movq %rbp, %rsp
    popq %rbp
    ret
```

**Saída no terminal:**

```text
42
```
