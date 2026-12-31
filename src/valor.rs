//! Modelo de valores em tempo de execução do kaju.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use num_bigint::BigInt;
use num_traits::{FromPrimitive, ToPrimitive};

use crate::ambiente::Ambiente;
use crate::ast::{Cmd, Parametro};
use crate::pilha;

pub type ListaRef = Rc<RefCell<Vec<Valor>>>;
pub type DicRef = Rc<RefCell<HashMap<String, Valor>>>;

/// Uma função definida em kaju, com o ambiente capturado (closure).
pub struct FuncaoKaju {
    pub nome: Option<String>,
    pub params: Vec<Parametro>,
    pub corpo: Vec<Cmd>,
    pub closure: Rc<RefCell<Ambiente>>,
}

/// Uma função embutida, implementada em Rust.
pub struct Nativa {
    pub nome: String,
    pub func: fn(Vec<Valor>) -> Result<Valor, String>,
}

/// Uma classe: nome, construtor, métodos, membros estáticos e superclasse.
pub struct ClasseKaju {
    pub nome: String,
    pub construtor: Option<Rc<FuncaoKaju>>,
    pub metodos: HashMap<String, Rc<FuncaoKaju>>,
    pub metodos_estaticos: HashMap<String, Rc<FuncaoKaju>>,
    pub campos_estaticos: RefCell<HashMap<String, Valor>>,
    pub superclasse: Option<Rc<ClasseKaju>>,
    /// Se esta classe foi declarada com `registro`, guarda os nomes dos campos
    /// (na ordem). Habilita construtor, igualdade estrutural e `paraTexto`
    /// automáticos. `None` para classes comuns.
    pub campos_registro: Option<Vec<String>>,
    /// `true` se esta "classe" é na verdade um `enum`: suas variantes são
    /// objetos-singleton guardados em campos estáticos, impressos como
    /// `Enum.Variante`.
    pub eh_enum: bool,
}

impl ClasseKaju {
    /// Procura um método na classe e, se não achar, sobe pela superclasse.
    /// Devolve o método e a classe onde ele foi encontrado (para o 'base').
    pub fn buscar_metodo(self: &Rc<Self>, nome: &str) -> Option<(Rc<FuncaoKaju>, Rc<ClasseKaju>)> {
        if let Some(m) = self.metodos.get(nome) {
            Some((m.clone(), self.clone()))
        } else if let Some(sup) = &self.superclasse {
            sup.buscar_metodo(nome)
        } else {
            None
        }
    }

    /// Procura um método estático subindo pela cadeia de herança.
    pub fn buscar_metodo_estatico(self: &Rc<Self>, nome: &str) -> Option<Rc<FuncaoKaju>> {
        if let Some(m) = self.metodos_estaticos.get(nome) {
            Some(m.clone())
        } else if let Some(sup) = &self.superclasse {
            sup.buscar_metodo_estatico(nome)
        } else {
            None
        }
    }

    /// Lê um campo estático, subindo pela cadeia de herança.
    pub fn campo_estatico(self: &Rc<Self>, nome: &str) -> Option<Valor> {
        if let Some(v) = self.campos_estaticos.borrow().get(nome) {
            Some(v.clone())
        } else if let Some(sup) = &self.superclasse {
            sup.campo_estatico(nome)
        } else {
            None
        }
    }

    /// Procura o construtor mais próximo na cadeia de herança.
    pub fn buscar_construtor(self: &Rc<Self>) -> Option<(Rc<FuncaoKaju>, Rc<ClasseKaju>)> {
        if let Some(c) = &self.construtor {
            Some((c.clone(), self.clone()))
        } else if let Some(sup) = &self.superclasse {
            sup.buscar_construtor()
        } else {
            None
        }
    }
}

/// Uma instância de uma classe.
pub struct Objeto {
    pub classe: Rc<ClasseKaju>,
    pub campos: HashMap<String, Valor>,
}

/// Um valor kaju.
#[derive(Clone)]
pub enum Valor {
    // Número é um único tipo para o usuário ('numero'), mas internamente
    // distingue inteiro (i64) de decimal (f64), à la Lua 5.3.
    Inteiro(i64),
    /// Inteiro de precisão arbitrária. Surge quando uma operação com inteiros
    /// estoura o alcance de i64 (ou de um literal grande demais). Mantém-se
    /// **canônico**: valores que cabem em i64 são sempre `Inteiro`, nunca aqui.
    GrandeInteiro(BigInt),
    Decimal(f64),
    Texto(String),
    Logico(bool),
    Lista(ListaRef),
    Dicionario(DicRef),
    Funcao(Rc<FuncaoKaju>),
    Nativa(Rc<Nativa>),
    Classe(Rc<ClasseKaju>),
    Objeto(Rc<RefCell<Objeto>>),
    Nulo,
}

/// Formata um decimal. Valores inteiros mostram ".0" para deixar claro que
/// são decimais (ex.: 10/2 -> "5.0"), distinguindo-os de inteiros de verdade.
pub fn formatar_decimal(n: f64) -> String {
    if n.is_finite() && n == n.trunc() && n.abs() < 1e15 {
        format!("{}.0", n as i64)
    } else {
        format!("{}", n)
    }
}

/// Cria um `Valor` inteiro a partir de um `BigInt`, demovendo para `Inteiro(i64)`
/// quando couber. Mantém a representação canônica (i64 sempre que possível).
pub fn inteiro_de_big(n: BigInt) -> Valor {
    match n.to_i64() {
        Some(i) => Valor::Inteiro(i),
        None => Valor::GrandeInteiro(n),
    }
}

impl Valor {
    /// Nome do tipo, como devolvido por `tipo(x)`.
    pub fn tipo_nome(&self) -> &'static str {
        match self {
            Valor::Inteiro(_) | Valor::GrandeInteiro(_) | Valor::Decimal(_) => "numero",
            Valor::Texto(_) => "texto",
            Valor::Logico(_) => "logico",
            Valor::Lista(_) => "lista",
            Valor::Dicionario(_) => "dicionario",
            Valor::Funcao(_) | Valor::Nativa(_) => "funcao",
            Valor::Classe(_) => "classe",
            Valor::Objeto(_) => "objeto",
            Valor::Nulo => "nulo",
        }
    }

    /// Veracidade: apenas `falso` e `nulo` são falsos (§3).
    pub fn eh_verdadeiro(&self) -> bool {
        !matches!(self, Valor::Logico(false) | Valor::Nulo)
    }

    /// Valor numérico como f64 (para operações/comparações mistas). None se não for número.
    pub fn como_f64(&self) -> Option<f64> {
        match self {
            Valor::Inteiro(i) => Some(*i as f64),
            Valor::GrandeInteiro(n) => n.to_f64(),
            Valor::Decimal(f) => Some(*f),
            _ => None,
        }
    }

    /// Ordem exata entre dois números: inteiros não passam por `f64`, que
    /// perde precisão acima de 2^53. `None` com NaN ou se não forem números.
    pub fn comparar_numeros(&self, outro: &Valor) -> Option<Ordering> {
        match (self, outro) {
            (Valor::Inteiro(a), Valor::Inteiro(b)) => Some(a.cmp(b)),
            (Valor::Decimal(a), Valor::Decimal(b)) => a.partial_cmp(b),
            (Valor::Decimal(f), inteiro) => inteiro.comparar_com_decimal(*f).map(Ordering::reverse),
            (inteiro, Valor::Decimal(f)) => inteiro.comparar_com_decimal(*f),
            _ => Some(self.como_big()?.cmp(&outro.como_big()?)),
        }
    }

    fn comparar_com_decimal(&self, f: f64) -> Option<Ordering> {
        // até 2^53 a conversão para f64 é exata
        if let Valor::Inteiro(i) = self {
            if i.unsigned_abs() <= 1 << 53 {
                return (*i as f64).partial_cmp(&f);
            }
        }
        let inteiro = self.como_big()?;
        if f.is_nan() {
            return None;
        }
        let Some(truncado) = BigInt::from_f64(f.trunc()) else {
            // só sobram os infinitos
            return Some(if f > 0.0 {
                Ordering::Less
            } else {
                Ordering::Greater
            });
        };
        // empatando na parte inteira, a fração decide
        Some(
            inteiro
                .cmp(&truncado)
                .then_with(|| 0.0.partial_cmp(&f.fract()).unwrap_or(Ordering::Equal)),
        )
    }

    /// Ordem total de números para ordenar listas: NaN vai para o fim.
    pub fn ordem_numerica(&self, outro: &Valor) -> Ordering {
        let eh_nan = |v: &Valor| matches!(v, Valor::Decimal(f) if f.is_nan());
        self.comparar_numeros(outro)
            .unwrap_or_else(|| eh_nan(self).cmp(&eh_nan(outro)))
    }

    /// Valor como `BigInt`, se for um inteiro (exato ou grande).
    pub fn como_big(&self) -> Option<BigInt> {
        match self {
            Valor::Inteiro(i) => Some(BigInt::from(*i)),
            Valor::GrandeInteiro(n) => Some(n.clone()),
            _ => None,
        }
    }

    /// Representação textual do valor (usada por `escreva` e `paraTexto`).
    pub fn para_texto(&self) -> String {
        self.texto_em(&mut HashSet::new())
    }

    /// Endereço de uma lista, dicionário ou objeto, usado para achar ciclos.
    pub fn endereco(&self) -> Option<usize> {
        match self {
            Valor::Lista(l) => Some(Rc::as_ptr(l) as *const u8 as usize),
            Valor::Dicionario(d) => Some(Rc::as_ptr(d) as *const u8 as usize),
            Valor::Objeto(o) => Some(Rc::as_ptr(o) as *const u8 as usize),
            _ => None,
        }
    }

    /// `abertos` guarda as coleções que estão sendo escritas: reencontrar uma
    /// delas significa que ela contém a si mesma.
    fn texto_em(&self, abertos: &mut HashSet<usize>) -> String {
        match self {
            Valor::Inteiro(i) => i.to_string(),
            Valor::GrandeInteiro(n) => n.to_string(),
            Valor::Decimal(f) => formatar_decimal(*f),
            Valor::Texto(t) => t.clone(),
            Valor::Logico(b) => if *b { "verdadeiro" } else { "falso" }.to_string(),
            Valor::Nulo => "nulo".to_string(),
            Valor::Lista(itens) => {
                let id = Rc::as_ptr(itens) as *const u8 as usize;
                if pilha::quase_cheia() || !abertos.insert(id) {
                    return "[...]".to_string();
                }
                let partes: Vec<String> =
                    itens.borrow().iter().map(|v| v.texto_em(abertos)).collect();
                abertos.remove(&id);
                format!("[{}]", partes.join(", "))
            }
            Valor::Dicionario(mapa) => {
                let id = Rc::as_ptr(mapa) as *const u8 as usize;
                if pilha::quase_cheia() || !abertos.insert(id) {
                    return "{...}".to_string();
                }
                let mapa = mapa.borrow();
                // ordena as chaves para uma saída estável e previsível
                let mut chaves: Vec<&String> = mapa.keys().collect();
                chaves.sort();
                let partes: Vec<String> = chaves
                    .iter()
                    .map(|c| format!("\"{}\": {}", c, mapa[*c].texto_em(abertos)))
                    .collect();
                abertos.remove(&id);
                format!("{{{}}}", partes.join(", "))
            }
            Valor::Funcao(f) => match &f.nome {
                Some(n) => format!("<funcao {}>", n),
                None => "<funcao anônima>".to_string(),
            },
            Valor::Nativa(n) => format!("<funcao embutida {}>", n.nome),
            Valor::Classe(c) => format!("<classe {}>", c.nome),
            Valor::Objeto(o) => format!("<objeto {}>", o.borrow().classe.nome),
        }
    }

    /// Igualdade estrutural (para `==` e `!=`).
    pub fn igual(&self, outro: &Valor) -> bool {
        match (self, outro) {
            (Valor::Inteiro(a), Valor::Inteiro(b)) => a == b,
            (Valor::GrandeInteiro(a), Valor::GrandeInteiro(b)) => a == b,
            // Um inteiro grande nunca é igual a um i64 (é sempre fora da faixa).
            (Valor::GrandeInteiro(_), Valor::Inteiro(_))
            | (Valor::Inteiro(_), Valor::GrandeInteiro(_)) => false,
            // Comparação mista/decimal é matemática: 5 == 5.0 é verdadeiro.
            (
                Valor::Inteiro(_) | Valor::GrandeInteiro(_) | Valor::Decimal(_),
                Valor::Inteiro(_) | Valor::GrandeInteiro(_) | Valor::Decimal(_),
            ) => self.comparar_numeros(outro) == Some(Ordering::Equal),
            (Valor::Texto(a), Valor::Texto(b)) => a == b,
            (Valor::Logico(a), Valor::Logico(b)) => a == b,
            (Valor::Nulo, Valor::Nulo) => true,
            (Valor::Lista(_), Valor::Lista(_))
            | (Valor::Dicionario(_), Valor::Dicionario(_))
            | (Valor::Objeto(_), Valor::Objeto(_)) => self.estrutura_igual(outro),
            (Valor::Funcao(a), Valor::Funcao(b)) => Rc::ptr_eq(a, b),
            (Valor::Nativa(a), Valor::Nativa(b)) => Rc::ptr_eq(a, b),
            (Valor::Classe(a), Valor::Classe(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }

    /// Listas, dicionários e registros comparam por conteúdo; objetos comuns,
    /// por identidade. (`igual` definido pelo usuário é tratado no
    /// interpretador, antes de chegar aqui.) Usa uma fila em vez de recursão e
    /// não revisita pares, então termina mesmo com estruturas cíclicas.
    fn estrutura_igual(&self, outro: &Valor) -> bool {
        let mut vistos = HashSet::new();
        let mut pendentes = vec![(self.clone(), outro.clone())];
        while let Some((a, b)) = pendentes.pop() {
            let (ida, idb) = (a.endereco(), b.endereco());
            if ida == idb || !vistos.insert((ida, idb)) {
                continue;
            }
            // valores simples são comparados na hora; coleções entram na fila
            let mut comparar = |x: &Valor, y: &Valor| {
                if x.endereco().is_some() && y.endereco().is_some() {
                    pendentes.push((x.clone(), y.clone()));
                    true
                } else {
                    x.igual(y)
                }
            };
            let iguais = match (&a, &b) {
                (Valor::Lista(a), Valor::Lista(b)) => {
                    let (a, b) = (a.borrow(), b.borrow());
                    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| comparar(x, y))
                }
                (Valor::Dicionario(a), Valor::Dicionario(b)) => {
                    let (a, b) = (a.borrow(), b.borrow());
                    a.len() == b.len()
                        && a.iter()
                            .all(|(k, v)| b.get(k).is_some_and(|w| comparar(v, w)))
                }
                (Valor::Objeto(a), Valor::Objeto(b)) => {
                    let (oa, ob) = (a.borrow(), b.borrow());
                    match &oa.classe.campos_registro {
                        Some(campos) if Rc::ptr_eq(&oa.classe, &ob.classe) => campos.iter().all(
                            |c| matches!((oa.campos.get(c), ob.campos.get(c)), (Some(x), Some(y)) if comparar(x, y)),
                        ),
                        _ => false,
                    }
                }
                _ => false,
            };
            if !iguais {
                return false;
            }
        }
        true
    }
}
