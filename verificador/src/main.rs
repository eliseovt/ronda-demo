// Verificador de Ronda, listas 1 y 2. Se usa el mismo código en la web y en el ejecutable local.
// cargo run --release --locked < acta.json
use drand_verify::{G2PubkeyRfc, Pubkey, derive_randomness};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

type Checked<T> = Result<T, &'static str>;
pub const PUBLIC_HASH: &str = "fa24e69e015bfc8fd8fa039dceb48250dd17ed5b9a7cf1c256846cd102011db4";
const KEY: &str = "83cf0f2896adee7eb8b5f01fcad3912212c437e0073e911fb90022d3e760183c8c4b450b6a0a6c3ac6a5776a2d1064510d1fec758c921cc22b0e17e63aaf4bcb5ed66304de9cf809bd274ca73bab4af5a6e9c76a4bc09e76eae8991ef5ece45a";
const GENESIS: u64 = 1692803367;
const PRIZE: &str = "Spotify Premium · 12 meses";
const PUBLIC_ID: &str = "ronda-publica-01";

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Lista {
    version: u32,
    id: String,
    premio: String,
    cierre: u64,
    red: String,
    ronda: u64,
    pub titulares: Vec<u32>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Compromiso {
    pub lista: Lista,
    pub huella: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Acta {
    pub compromiso: Compromiso,
    firma: String,
    azar: String,
    pub ganador: u32,
    suplentes: Vec<u32>,
}

fn round(time: u64, public: bool) -> Checked<u64> {
    if !(GENESIS..=4102444800).contains(&time) {
        return Err("Fecha de cierre no válida.");
    }
    let wait = if public { 180 } else { 9 };
    Ok(1 + (time + wait - GENESIS).div_ceil(3))
}

impl Lista {
    fn digest(&self) -> Checked<String> {
        let public = self.id == PUBLIC_ID;
        if !public && !(self.id.len() == 32 && self.id.bytes().all(|x| x.is_ascii_hexdigit())) {
            return Err("Identificador de prueba no válido.");
        }
        if !(self.version == 1 || (!public && self.version == 2))
            || self.premio != PRIZE
            || self.red != "quicknet"
            || round(self.cierre, public)? != self.ronda
        {
            return Err("Las reglas o la ronda no coinciden con el método publicado.");
        }
        if self.titulares.is_empty() || self.titulares.len() > 100000 {
            return Err("Cantidad de tickets no válida.");
        }
        let mut counts = HashMap::new();
        for (index, owner) in self.titulares.iter().enumerate() {
            let count = counts.entry(*owner).or_insert(0u32);
            if *count == 0 && *owner != index as u32 + 1 {
                return Err("La lista de titulares no es válida.");
            }
            *count += 1;
        }
        // V2 incluye extras simulados. El acta verifica la selección sobre la lista,
        // sin exponer los pedidos ni acreditar los movimientos de pago.
        if self.version == 1
            && (counts.values().any(|&n| n != 1 && n != 11)
                || counts.values().filter(|&&n| n == 11).count() * 10 >= counts.len())
        {
            return Err("La lista contiene bonificaciones incompatibles con las bases.");
        }
        let bytes = serde_json::to_vec(self).map_err(|_| "No se pudo leer la lista.")?;
        let digest = hex::encode(Sha256::digest(&bytes));
        if public && digest != PUBLIC_HASH {
            return Err("La lista difiere del compromiso público.");
        }
        Ok(digest)
    }
}
impl Compromiso {
    #[cfg(target_arch = "wasm32")]
    pub fn local(id: String, cierre: u64, titulares: Vec<u32>, extras: bool) -> Checked<Self> {
        if id == PUBLIC_ID {
            return Err("Identificador reservado.");
        }
        let lista = Lista {
            version: if extras { 2 } else { 1 },
            id,
            premio: PRIZE.into(),
            cierre,
            red: "quicknet".into(),
            ronda: round(cierre, false)?,
            titulares,
        };
        Ok(Self {
            huella: lista.digest()?,
            lista,
        })
    }
    pub fn resolve(&self, firma: &str) -> Checked<Acta> {
        if self.lista.digest()? != self.huella {
            return Err("La huella SHA-256 no corresponde a la lista.");
        }
        let sig = hex::decode(firma).map_err(|_| "Firma no válida.")?;
        if sig.len() != 48 || hex::encode(&sig) != firma {
            return Err("Formato de firma no válido.");
        }
        let pk = G2PubkeyRfc::from_variable(&hex::decode(KEY).unwrap())
            .map_err(|_| "Clave pública no válida.")?;
        if !pk.verify(self.lista.ronda, &[], &sig).unwrap_or(false) {
            return Err("La firma de drand no corresponde a la ronda fijada.");
        }
        let azar = hex::encode(derive_randomness(&sig));
        let mut pool: Vec<_> = self.lista.titulares.iter().copied().enumerate().collect();
        let mut selected = vec![];
        for counter in 0u64.. {
            let n = pool.len() as u64;
            if n == 0 || selected.len() == 3 {
                break;
            }
            let digest =
                Sha256::digest(format!("RONDA1|{}|{azar}|{counter}", self.huella).as_bytes());
            let x = u32::from_be_bytes(digest[..4].try_into().unwrap()) as u64;
            if x >= (1u64 << 32) / n * n {
                continue;
            }
            let (index, owner) = pool[(x % n) as usize];
            selected.push(index as u32 + 1);
            pool.retain(|&(_, o)| o != owner);
        }
        Ok(Acta {
            compromiso: self.clone(),
            firma: firma.into(),
            azar,
            ganador: selected.remove(0),
            suplentes: selected,
        })
    }
}
impl Acta {
    pub fn verify(&self) -> Checked<()> {
        let check = self.compromiso.resolve(&self.firma)?;
        if &check != self {
            return Err("El azar, el ganador o los suplentes no coinciden con el cálculo.");
        }
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::io::Read;
    let acta: Acta = serde_json::from_reader(std::io::stdin().take(2_000_000))?;
    acta.verify()?;
    println!(
        "Firma, lista y cálculo válidos. Ganador #{} · Suplentes {:?}",
        acta.ganador, acta.suplentes
    );
    if acta.compromiso.lista.version == 2 {
        println!(
            "Lista con extras simulados. El acta solo comprueba la selección, sin validar pagos o invitaciones."
        );
    }
    if acta.compromiso.huella == PUBLIC_HASH {
        println!("Coincide con el ejemplo público.")
    } else {
        println!("Prueba local sin sello de tiempo externo.")
    }
    Ok(())
}
