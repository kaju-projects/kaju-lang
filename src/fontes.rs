//! Os textos-fonte carregados (arquivos, módulos e entradas do REPL), para um erro
//! mostrar o trecho do lugar de onde veio, e não do programa principal.

use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    static FONTES: RefCell<Vec<(Rc<str>, Rc<str>)>> = const { RefCell::new(Vec::new()) };
}

/// Guarda uma fonte e devolve o número dela, que os `Span` carregam. O zero fica
/// para "sem fonte".
pub fn registrar(nome: &str, texto: &str) -> u32 {
    FONTES.with_borrow_mut(|fontes| {
        fontes.push((nome.into(), sem_bom(texto).into()));
        fontes.len() as u32
    })
}

/// Nome e texto de uma fonte registrada.
pub fn obter(numero: u32) -> Option<(Rc<str>, Rc<str>)> {
    let i = (numero as usize).checked_sub(1)?;
    FONTES.with_borrow(|fontes| fontes.get(i).cloned())
}

/// Tira a marca invisível que alguns editores do Windows põem no começo do arquivo.
pub fn sem_bom(texto: &str) -> &str {
    texto.strip_prefix('\u{feff}').unwrap_or(texto)
}
