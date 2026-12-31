//! Escrita na saída padrão sem o panic do `println!`.

use std::io::{self, Write};

pub fn escrever(texto: &str) {
    verificar(io::stdout().write_all(texto.as_bytes()));
}

pub fn linha(texto: &str) {
    verificar(writeln!(io::stdout(), "{texto}"));
}

pub fn descarregar() {
    verificar(io::stdout().flush());
}

/// Pipe fechado (ex.: `| head -1`) encerra em silêncio; outra falha, com aviso.
fn verificar(resultado: io::Result<()>) {
    let Err(erro) = resultado else { return };
    if erro.kind() == io::ErrorKind::BrokenPipe {
        std::process::exit(0);
    }
    let _ = writeln!(io::stderr(), "kaju: não consegui escrever na saída: {erro}");
    std::process::exit(1);
}
