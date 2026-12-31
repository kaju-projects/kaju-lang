//! Roda o interpretador numa thread com pilha grande e avisa quando ela está
//! perto de acabar, para a recursão virar erro em vez de derrubar o processo.

use std::cell::Cell;
use std::process::ExitCode;

const MIB: usize = 1024 * 1024;

thread_local! {
    /// Endereço da base da pilha e quanto dela pode ser usado (0 = sem guarda).
    static GUARDA: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

fn endereco_atual() -> usize {
    let marca = 0u8;
    std::hint::black_box(&marca) as *const u8 as usize
}

/// Executa `principal` numa thread com pilha grande. A memória só é usada de
/// fato conforme a recursão avança; se o sistema recusar o tamanho, tenta menos.
pub fn executar(principal: fn() -> ExitCode) -> ExitCode {
    for tamanho in [512 * MIB, 256 * MIB, 64 * MIB, 16 * MIB] {
        let thread = std::thread::Builder::new()
            .stack_size(tamanho)
            .spawn(move || {
                // a folga cobre o que roda entre uma verificação e outra
                GUARDA.set((endereco_atual(), tamanho - tamanho / 4));
                principal()
            });
        if let Ok(t) = thread {
            return t.join().unwrap_or(ExitCode::from(101));
        }
    }
    principal()
}

/// `true` quando a recursão já consumiu a parte utilizável da pilha.
pub fn quase_cheia() -> bool {
    let (base, limite) = GUARDA.get();
    limite != 0 && base.abs_diff(endereco_atual()) > limite
}
