.globl main
main:
    pushq %rbp
    movq %rsp, %rbp
    subq $16, %rsp

    movl $10, %eax
    movl %eax, -4(%rbp)

.section .note.GNU-stack,"",@progbits
