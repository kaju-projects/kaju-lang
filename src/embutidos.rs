//! Funções embutidas (biblioteca padrão global) — ver a especificação.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ambiente::Ambiente;
use crate::pilha;
use crate::saida;
use crate::valor::{Nativa, Valor, inteiro_de_big};
use num_bigint::BigInt;
use num_traits::FromPrimitive;

/// Registra todas as funções embutidas no ambiente global.
pub fn registrar(amb: &Rc<RefCell<Ambiente>>) {
    let mut a = amb.borrow_mut();
    // Núcleo
    registrar_uma(&mut a, "escreva", escreva);
    registrar_uma(&mut a, "escrevaSemQuebra", escreva_sem_quebra);
    registrar_uma(&mut a, "leia", leia);
    registrar_uma(&mut a, "pergunte", pergunte);
    registrar_uma(&mut a, "tamanho", tamanho);
    registrar_uma(&mut a, "tipo", tipo);
    registrar_uma(&mut a, "classeDe", classe_de);
    registrar_uma(&mut a, "afirme", afirme);
    registrar_uma(&mut a, "paraTexto", para_texto);
    registrar_uma(&mut a, "paraNumero", para_numero);
    registrar_uma(&mut a, "paraInteiro", para_inteiro);
    registrar_uma(&mut a, "intervalo", intervalo);
    registrar_uma(&mut a, "agora", agora);
    registrar_uma(&mut a, "relogio", relogio);
    registrar_uma(&mut a, "formatarData", formatar_data);
    registrar_uma(&mut a, "arredondePara", arredonde_para);
    registrar_uma(&mut a, "formateDecimal", formate_decimal);
    // JSON
    registrar_uma(&mut a, "paraJSON", para_json);
    registrar_uma(&mut a, "deJSON", de_json);
    // Matemática
    registrar_uma(&mut a, "raiz", raiz);
    registrar_uma(&mut a, "absoluto", absoluto);
    registrar_uma(&mut a, "potencia", potencia);
    registrar_uma(&mut a, "piso", piso);
    registrar_uma(&mut a, "teto", teto);
    registrar_uma(&mut a, "arredonde", arredonde);
    registrar_uma(&mut a, "aleatorio", aleatorio);
    registrar_uma(&mut a, "minimo", minimo);
    registrar_uma(&mut a, "maximo", maximo);
    registrar_uma(&mut a, "seno", seno);
    registrar_uma(&mut a, "cosseno", cosseno);
    registrar_uma(&mut a, "log", log);
    // Arquivos
    registrar_uma(&mut a, "leiaArquivo", leia_arquivo);
    registrar_uma(&mut a, "escrevaArquivo", escreva_arquivo);
    registrar_uma(&mut a, "existeArquivo", existe_arquivo);
    a.definir("PI", Valor::Decimal(std::f64::consts::PI), true);
}

fn registrar_uma(amb: &mut Ambiente, nome: &str, func: fn(Vec<Valor>) -> Result<Valor, String>) {
    amb.definir(
        nome,
        Valor::Nativa(Rc::new(Nativa {
            nome: nome.to_string(),
            func,
        })),
        true,
    );
}

/// `afirme(condicao)` ou `afirme(condicao, mensagem)`: falha se a condição for
/// falsa. O interpretador intercepta esta embutida para emitir o código K231;
/// este corpo é apenas um fallback caso ela seja chamada de forma indireta.
fn afirme(args: Vec<Valor>) -> Result<Valor, String> {
    let ok = args.first().map(|v| v.eh_verdadeiro()).unwrap_or(false);
    if ok {
        Ok(Valor::Nulo)
    } else {
        match args.get(1) {
            Some(m) => Err(format!("afirmação falhou: {}", m.para_texto())),
            None => Err("afirmação falhou".to_string()),
        }
    }
}

fn escreva(args: Vec<Valor>) -> Result<Valor, String> {
    let partes: Vec<String> = args.iter().map(|v| v.para_texto()).collect();
    saida::linha(&partes.join(" "));
    Ok(Valor::Nulo)
}

fn tamanho(args: Vec<Valor>) -> Result<Valor, String> {
    let arg = um_argumento("tamanho", &args)?;
    match arg {
        Valor::Texto(t) => Ok(Valor::Inteiro(t.chars().count() as i64)),
        Valor::Lista(l) => Ok(Valor::Inteiro(l.borrow().len() as i64)),
        Valor::Dicionario(d) => Ok(Valor::Inteiro(d.borrow().len() as i64)),
        outro => Err(format!(
            "'tamanho' espera um 'texto', 'lista' ou 'dicionario', mas recebeu um '{}'",
            outro.tipo_nome()
        )),
    }
}

fn tipo(args: Vec<Valor>) -> Result<Valor, String> {
    let arg = um_argumento("tipo", &args)?;
    Ok(Valor::Texto(arg.tipo_nome().to_string()))
}

fn classe_de(args: Vec<Valor>) -> Result<Valor, String> {
    let arg = um_argumento("classeDe", &args)?;
    match arg {
        Valor::Objeto(o) => Ok(Valor::Texto(o.borrow().classe.nome.clone())),
        outro => Err(format!(
            "'classeDe' espera um 'objeto', mas recebeu um '{}'",
            outro.tipo_nome()
        )),
    }
}

fn para_texto(args: Vec<Valor>) -> Result<Valor, String> {
    let arg = um_argumento("paraTexto", &args)?;
    Ok(Valor::Texto(arg.para_texto()))
}

/// Lê um inteiro de qualquer tamanho: dígitos, com sinal opcional.
fn ler_inteiro(texto: &str) -> Option<Valor> {
    let digitos = texto.strip_prefix(['+', '-']).unwrap_or(texto);
    if digitos.is_empty() || !digitos.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: BigInt = digitos.parse().ok()?;
    Some(inteiro_de_big(if texto.starts_with('-') { -n } else { n }))
}

fn para_numero(args: Vec<Valor>) -> Result<Valor, String> {
    let arg = um_argumento("paraNumero", &args)?;
    match arg {
        Valor::Inteiro(_) | Valor::GrandeInteiro(_) | Valor::Decimal(_) => Ok(arg.clone()),
        Valor::Logico(b) => Ok(Valor::Inteiro(if *b { 1 } else { 0 })),
        Valor::Texto(t) => {
            let limpo = t.trim();
            // Só dígitos -> inteiro exato; com ponto ou expoente -> decimal.
            if let Some(i) = ler_inteiro(limpo) {
                Ok(i)
            } else {
                limpo
                    .parse::<f64>()
                    .map(Valor::Decimal)
                    .map_err(|_| format!("não consegui converter o texto \"{}\" em número", t))
            }
        }
        outro => Err(format!(
            "não é possível converter um '{}' em número",
            outro.tipo_nome()
        )),
    }
}

fn escreva_sem_quebra(args: Vec<Valor>) -> Result<Valor, String> {
    let partes: Vec<String> = args.iter().map(|v| v.para_texto()).collect();
    saida::escrever(&partes.join(" "));
    saida::descarregar();
    Ok(Valor::Nulo)
}

fn ler_linha() -> Result<String, String> {
    use std::io::BufRead;
    let mut linha = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut linha)
        .map_err(|e| format!("erro ao ler a entrada: {}", e))?;
    Ok(linha.trim_end_matches(['\n', '\r']).to_string())
}

fn leia(args: Vec<Valor>) -> Result<Valor, String> {
    if !args.is_empty() {
        return Err(format!(
            "'leia' não espera argumentos, mas recebeu {}",
            args.len()
        ));
    }
    Ok(Valor::Texto(ler_linha()?))
}

/// pergunte(texto) -> mostra o texto (sem quebra) e lê uma linha da entrada.
fn pergunte(args: Vec<Valor>) -> Result<Valor, String> {
    if args.len() > 1 {
        return Err(format!(
            "'pergunte' espera no máximo 1 argumento (a pergunta), mas recebeu {}",
            args.len()
        ));
    }
    if let Some(p) = args.first() {
        saida::escrever(&p.para_texto());
        saida::descarregar();
    }
    Ok(Valor::Texto(ler_linha()?))
}

// ---- Arquivos ----

fn leia_arquivo(args: Vec<Valor>) -> Result<Valor, String> {
    let caminho = match um_argumento("leiaArquivo", &args)? {
        Valor::Texto(t) => t.clone(),
        outro => {
            return Err(format!(
                "'leiaArquivo' espera um 'texto' com o caminho, mas recebeu um '{}'",
                outro.tipo_nome()
            ));
        }
    };
    std::fs::read_to_string(&caminho)
        .map(Valor::Texto)
        .map_err(|e| format!("não consegui ler o arquivo \"{}\": {}", caminho, e))
}

fn escreva_arquivo(args: Vec<Valor>) -> Result<Valor, String> {
    if args.len() != 2 {
        return Err(format!(
            "'escrevaArquivo' espera 2 argumentos (caminho, conteúdo), mas recebeu {}",
            args.len()
        ));
    }
    let caminho = match &args[0] {
        Valor::Texto(t) => t.clone(),
        outro => {
            return Err(format!(
                "'escrevaArquivo' espera um 'texto' no caminho, mas recebeu um '{}'",
                outro.tipo_nome()
            ));
        }
    };
    let conteudo = args[1].para_texto();
    std::fs::write(&caminho, conteudo)
        .map(|_| Valor::Nulo)
        .map_err(|e| format!("não consegui escrever no arquivo \"{}\": {}", caminho, e))
}

fn existe_arquivo(args: Vec<Valor>) -> Result<Valor, String> {
    match um_argumento("existeArquivo", &args)? {
        Valor::Texto(t) => Ok(Valor::Logico(std::path::Path::new(t).exists())),
        outro => Err(format!(
            "'existeArquivo' espera um 'texto', mas recebeu um '{}'",
            outro.tipo_nome()
        )),
    }
}

// ---- Matemática ----

fn raiz(args: Vec<Valor>) -> Result<Valor, String> {
    let x = um_numero("raiz", &args)?;
    if x < 0.0 {
        return Err("'raiz' não aceita números negativos".into());
    }
    Ok(Valor::Decimal(x.sqrt()))
}

fn absoluto(args: Vec<Valor>) -> Result<Valor, String> {
    // Preserva o tipo: inteiro -> inteiro, decimal -> decimal.
    match um_argumento("absoluto", &args)? {
        // o módulo do menor i64 não cabe em i64: vira inteiro grande
        Valor::Inteiro(i) => Ok(inteiro_de_big(BigInt::from(i.unsigned_abs()))),
        Valor::GrandeInteiro(n) => Ok(inteiro_de_big(BigInt::from(n.magnitude().clone()))),
        Valor::Decimal(f) => Ok(Valor::Decimal(f.abs())),
        outro => Err(format!(
            "'absoluto' espera um 'numero', mas recebeu um '{}'",
            outro.tipo_nome()
        )),
    }
}

// piso/teto/arredonde produzem números inteiros por definição.
fn piso(args: Vec<Valor>) -> Result<Valor, String> {
    para_inteiro_exato("piso", &args, f64::floor)
}

fn teto(args: Vec<Valor>) -> Result<Valor, String> {
    para_inteiro_exato("teto", &args, f64::ceil)
}

fn arredonde(args: Vec<Valor>) -> Result<Valor, String> {
    para_inteiro_exato("arredonde", &args, f64::round)
}

/// Inteiros passam direto; decimais são arredondados sem limite de tamanho.
fn para_inteiro_exato(
    nome: &str,
    args: &[Valor],
    arredondar: fn(f64) -> f64,
) -> Result<Valor, String> {
    match um_argumento(nome, args)? {
        v @ (Valor::Inteiro(_) | Valor::GrandeInteiro(_)) => Ok(v.clone()),
        outro => BigInt::from_f64(arredondar(como_numero(nome, outro)?))
            .map(inteiro_de_big)
            .ok_or_else(|| format!("'{nome}' não aceita NaN nem infinito")),
    }
}

fn potencia(args: Vec<Valor>) -> Result<Valor, String> {
    if args.len() != 2 {
        return Err(format!(
            "'potencia' espera 2 argumentos, mas recebeu {}",
            args.len()
        ));
    }
    // inteiro^inteiro(>=0) -> inteiro exato; senão decimal.
    if let (Some(base), Some(exp)) = (args[0].como_big(), args[1].como_big()) {
        if exp >= BigInt::from(0) {
            return potencia_inteira(base, exp);
        }
    }
    let base = como_numero("potencia", &args[0])?;
    let exp = como_numero("potencia", &args[1])?;
    Ok(Valor::Decimal(base.powf(exp)))
}

/// Tamanho máximo aproximado do resultado (cerca de 300 mil dígitos).
const LIMITE_BITS_POTENCIA: u64 = 1_000_000;

fn potencia_inteira(base: BigInt, exp: BigInt) -> Result<Valor, String> {
    // 0, 1 e -1 não crescem, então aceitam qualquer expoente
    if base.bits() <= 1 {
        let par = !exp.bit(0);
        let r = if exp == BigInt::from(0) || (par && base < BigInt::from(0)) {
            BigInt::from(1)
        } else {
            base
        };
        return Ok(inteiro_de_big(r));
    }
    u32::try_from(&exp)
        .ok()
        .filter(|&e| base.bits().saturating_mul(u64::from(e)) <= LIMITE_BITS_POTENCIA)
        .map(|e| inteiro_de_big(base.pow(e)))
        .ok_or_else(|| format!("'potencia' geraria um número grande demais (expoente {exp})"))
}

fn aleatorio(args: Vec<Valor>) -> Result<Valor, String> {
    if !args.is_empty() {
        return Err(format!(
            "'aleatorio' não espera argumentos, mas recebeu {}",
            args.len()
        ));
    }
    Ok(Valor::Decimal(proximo_aleatorio()))
}

/// Maior quantidade de itens que `intervalo` aceita criar.
const LIMITE_INTERVALO: i128 = 50_000_000;

/// intervalo(inicio, fim) -> lista de inteiros [inicio, fim).
fn intervalo(args: Vec<Valor>) -> Result<Valor, String> {
    if args.len() != 2 {
        return Err(format!(
            "'intervalo' espera 2 argumentos (inicio, fim), mas recebeu {}",
            args.len()
        ));
    }
    let inicio = como_inteiro("intervalo", &args[0])?;
    let fim = como_inteiro("intervalo", &args[1])?;
    let grande_demais =
        || format!("'intervalo' de {inicio} até {fim} geraria uma lista grande demais; use 'para'");
    let quantos = (i128::from(fim) - i128::from(inicio)).max(0);
    if quantos > LIMITE_INTERVALO {
        return Err(grande_demais());
    }
    let mut itens: Vec<Valor> = Vec::new();
    itens
        .try_reserve_exact(quantos as usize)
        .map_err(|_| grande_demais())?;
    itens.extend((inicio..fim).map(Valor::Inteiro));
    Ok(Valor::Lista(Rc::new(RefCell::new(itens))))
}

/// agora() -> segundos inteiros desde 1970 (tempo Unix).
fn agora(args: Vec<Valor>) -> Result<Valor, String> {
    if !args.is_empty() {
        return Err(format!(
            "'agora' não espera argumentos, mas recebeu {}",
            args.len()
        ));
    }
    let segundos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    Ok(Valor::Inteiro(segundos))
}

/// arredondePara(numero, casas) -> decimal arredondado a N casas decimais.
fn arredonde_para(args: Vec<Valor>) -> Result<Valor, String> {
    if args.len() != 2 {
        return Err(format!(
            "'arredondePara' espera 2 argumentos (numero, casas), mas recebeu {}",
            args.len()
        ));
    }
    let n = como_numero("arredondePara", &args[0])?;
    let casas = como_inteiro("arredondePara", &args[1])?;
    if casas < 0 {
        return Err("'arredondePara' não aceita número de casas negativo".into());
    }
    let fator = 10f64.powi(casas as i32);
    Ok(Valor::Decimal((n * fator).round() / fator))
}

/// relogio() -> milissegundos desde 1970 (útil para medir durações).
fn relogio(args: Vec<Valor>) -> Result<Valor, String> {
    if !args.is_empty() {
        return Err(format!(
            "'relogio' não espera argumentos, mas recebeu {}",
            args.len()
        ));
    }
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Ok(Valor::Inteiro(ms))
}

/// formatarData(segundos) -> "AAAA-MM-DD HH:MM:SS" em UTC.
fn formatar_data(args: Vec<Valor>) -> Result<Valor, String> {
    let seg = como_inteiro("formatarData", um_argumento("formatarData", &args)?)?;
    let dias = seg.div_euclid(86400);
    let resto = seg.rem_euclid(86400);
    let (h, m, s) = (resto / 3600, (resto % 3600) / 60, resto % 60);
    let (ano, mes, dia) = civil_de_dias(dias);
    Ok(Valor::Texto(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        ano, mes, dia, h, m, s
    )))
}

/// Converte dias desde 1970-01-01 em (ano, mês, dia). Algoritmo de Howard Hinnant.
fn civil_de_dias(dias: i64) -> (i64, i64, i64) {
    let z = dias + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

// ---- JSON ----

fn para_json(args: Vec<Valor>) -> Result<Valor, String> {
    let v = valor_para_json(um_argumento("paraJSON", &args)?, &mut HashSet::new())?;
    Ok(Valor::Texto(v.to_string()))
}

/// `abertos` guarda as coleções em conversão, para recusar ciclos.
fn valor_para_json(v: &Valor, abertos: &mut HashSet<usize>) -> Result<serde_json::Value, String> {
    use serde_json::Value;
    if pilha::quase_cheia() {
        return Err("'paraJSON': estrutura aninhada fundo demais".into());
    }
    let id = v.endereco();
    if id.is_some_and(|id| !abertos.insert(id)) {
        return Err("'paraJSON': a estrutura contém a si mesma e não pode virar JSON".into());
    }
    let json = match v {
        Valor::Inteiro(i) => Value::from(*i),
        // Inteiro grande não cabe num número JSON exato; serializa como f64 (aprox.).
        Valor::GrandeInteiro(n) => {
            use num_traits::ToPrimitive;
            let f = n
                .to_f64()
                .filter(|x| x.is_finite())
                .ok_or("inteiro grande demais para virar JSON")?;
            serde_json::Number::from_f64(f)
                .map(Value::Number)
                .ok_or("inteiro grande demais para virar JSON")?
        }
        Valor::Decimal(f) => serde_json::Number::from_f64(*f)
            .map(Value::Number)
            .ok_or("número não finito não pode virar JSON")?,
        Valor::Texto(t) => Value::from(t.clone()),
        Valor::Logico(b) => Value::from(*b),
        Valor::Nulo => Value::Null,
        Valor::Lista(l) => {
            let mut arr = Vec::new();
            for it in l.borrow().iter() {
                arr.push(valor_para_json(it, abertos)?);
            }
            Value::Array(arr)
        }
        Valor::Dicionario(d) => {
            let mut mapa = serde_json::Map::new();
            for (k, val) in d.borrow().iter() {
                mapa.insert(k.clone(), valor_para_json(val, abertos)?);
            }
            Value::Object(mapa)
        }
        outro => {
            return Err(format!(
                "não é possível converter '{}' para JSON",
                outro.tipo_nome()
            ));
        }
    };
    if let Some(id) = id {
        abertos.remove(&id);
    }
    Ok(json)
}

fn de_json(args: Vec<Valor>) -> Result<Valor, String> {
    let texto = match um_argumento("deJSON", &args)? {
        Valor::Texto(t) => t.clone(),
        outro => {
            return Err(format!(
                "'deJSON' espera um 'texto', mas recebeu um '{}'",
                outro.tipo_nome()
            ));
        }
    };
    let v: serde_json::Value =
        serde_json::from_str(&texto).map_err(|e| format!("JSON inválido: {}", e))?;
    Ok(json_para_valor(v))
}

fn json_para_valor(v: serde_json::Value) -> Valor {
    use serde_json::Value;
    match v {
        Value::Null => Valor::Nulo,
        Value::Bool(b) => Valor::Logico(b),
        Value::Number(n) => match n.as_i64() {
            Some(i) => Valor::Inteiro(i),
            None => Valor::Decimal(n.as_f64().unwrap_or(0.0)),
        },
        Value::String(s) => Valor::Texto(s),
        Value::Array(a) => Valor::Lista(Rc::new(RefCell::new(
            a.into_iter().map(json_para_valor).collect(),
        ))),
        Value::Object(o) => {
            let mut m = HashMap::new();
            for (k, val) in o {
                m.insert(k, json_para_valor(val));
            }
            Valor::Dicionario(Rc::new(RefCell::new(m)))
        }
    }
}

/// formateDecimal(numero, casas) -> texto com exatamente N casas decimais.
fn formate_decimal(args: Vec<Valor>) -> Result<Valor, String> {
    if args.len() != 2 {
        return Err(format!(
            "'formateDecimal' espera 2 argumentos (numero, casas), mas recebeu {}",
            args.len()
        ));
    }
    let n = como_numero("formateDecimal", &args[0])?;
    let casas = como_inteiro("formateDecimal", &args[1])?;
    if casas < 0 {
        return Err("'formateDecimal' não aceita número de casas negativo".into());
    }
    // o formatador do Rust não vai além disso
    if casas > i64::from(u16::MAX) {
        return Err(format!(
            "'formateDecimal' aceita no máximo {} casas, mas recebeu {casas}",
            u16::MAX
        ));
    }
    Ok(Valor::Texto(format!("{:.*}", casas as usize, n)))
}

fn para_inteiro(args: Vec<Valor>) -> Result<Valor, String> {
    match um_argumento("paraInteiro", &args)? {
        v @ (Valor::Inteiro(_) | Valor::GrandeInteiro(_)) => Ok(v.clone()),
        // trunca em direção a zero
        Valor::Decimal(_) => para_inteiro_exato("paraInteiro", &args, f64::trunc),
        Valor::Logico(b) => Ok(Valor::Inteiro(if *b { 1 } else { 0 })),
        Valor::Texto(t) => ler_inteiro(t.trim())
            .ok_or_else(|| format!("não consegui converter o texto \"{}\" em inteiro", t)),
        outro => Err(format!(
            "não é possível converter um '{}' em inteiro",
            outro.tipo_nome()
        )),
    }
}

/// Preserva inteiro quando ambos são inteiros; senão decimal.
fn extremo(nome: &str, args: &[Valor], escolher_maior: bool) -> Result<Valor, String> {
    if args.len() < 2 {
        return Err(format!("'{}' espera pelo menos 2 números", nome));
    }
    let mut melhor = args[0].clone();
    como_numero(nome, &args[0])?;
    let procurada = if escolher_maior {
        Ordering::Greater
    } else {
        Ordering::Less
    };
    for v in &args[1..] {
        como_numero(nome, v)?;
        if v.comparar_numeros(&melhor) == Some(procurada) {
            melhor = v.clone();
        }
    }
    Ok(melhor)
}

fn minimo(args: Vec<Valor>) -> Result<Valor, String> {
    extremo("minimo", &args, false)
}

fn maximo(args: Vec<Valor>) -> Result<Valor, String> {
    extremo("maximo", &args, true)
}

fn seno(args: Vec<Valor>) -> Result<Valor, String> {
    Ok(Valor::Decimal(um_numero("seno", &args)?.sin()))
}

fn cosseno(args: Vec<Valor>) -> Result<Valor, String> {
    Ok(Valor::Decimal(um_numero("cosseno", &args)?.cos()))
}

fn log(args: Vec<Valor>) -> Result<Valor, String> {
    let x = um_numero("log", &args)?;
    if x <= 0.0 {
        return Err("'log' só aceita números positivos".into());
    }
    Ok(Valor::Decimal(x.ln()))
}

/// Gerador pseudoaleatório simples (xorshift64) com semente do relógio.
/// Suficiente para uso geral; não é criptograficamente seguro.
fn proximo_aleatorio() -> f64 {
    thread_local! {
        static ESTADO: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    ESTADO.with(|estado| {
        let mut x = estado.get();
        if x == 0 {
            x = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x9e3779b97f4a7c15)
                | 1;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        estado.set(x);
        // mapeia para [0, 1) usando 53 bits de mantissa
        (x >> 11) as f64 / ((1u64 << 53) as f64)
    })
}

/// Garante que a função recebeu exatamente um argumento.
fn um_argumento<'a>(nome: &str, args: &'a [Valor]) -> Result<&'a Valor, String> {
    if args.len() != 1 {
        Err(format!(
            "'{}' espera exatamente 1 argumento, mas recebeu {}",
            nome,
            args.len()
        ))
    } else {
        Ok(&args[0])
    }
}

/// Garante um único argumento numérico.
fn um_numero(nome: &str, args: &[Valor]) -> Result<f64, String> {
    como_numero(nome, um_argumento(nome, args)?)
}

fn como_numero(nome: &str, v: &Valor) -> Result<f64, String> {
    v.como_f64().ok_or_else(|| {
        format!(
            "'{}' espera um 'numero', mas recebeu um '{}'",
            nome,
            v.tipo_nome()
        )
    })
}

fn como_inteiro(nome: &str, v: &Valor) -> Result<i64, String> {
    match v {
        Valor::Inteiro(i) => Ok(*i),
        Valor::Decimal(f) if f.fract() == 0.0 => Ok(*f as i64),
        outro => Err(format!(
            "'{}' espera um inteiro, mas recebeu um '{}'",
            nome,
            outro.tipo_nome()
        )),
    }
}
