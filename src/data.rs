//! Datas civis próprias (sem crates): parse `AAAA-MM-DD`, dia da semana
//! e soma de dias, pelo algoritmo days-from-civil de Howard Hinnant.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Data {
    pub ano: i32,
    pub mes: u32,
    pub dia: u32,
}

pub const DIAS_SEMANA: [&str; 7] = [
    "segunda-feira",
    "terça-feira",
    "quarta-feira",
    "quinta-feira",
    "sexta-feira",
    "sábado",
    "domingo",
];

pub const MESES: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

fn bissexto(ano: i32) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

fn dias_no_mes(ano: i32, mes: u32) -> u32 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if bissexto(ano) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

impl Data {
    pub fn nova(ano: i32, mes: u32, dia: u32) -> Result<Data, String> {
        if !(1..=12).contains(&mes) || dia < 1 || dia > dias_no_mes(ano, mes) {
            return Err(format!("data civil inválida: {ano:04}-{mes:02}-{dia:02}"));
        }
        Ok(Data { ano, mes, dia })
    }

    pub fn parse(texto: &str) -> Result<Data, String> {
        let t = texto.trim();
        let partes: Vec<&str> = t.split('-').collect();
        if partes.len() != 3 || partes[0].len() != 4 || partes[1].len() != 2 || partes[2].len() != 2
        {
            return Err(format!("data fora do formato AAAA-MM-DD: {texto:?}"));
        }
        let ano: i32 = partes[0]
            .parse()
            .map_err(|_| format!("ano inválido em {texto:?}"))?;
        let mes: u32 = partes[1]
            .parse()
            .map_err(|_| format!("mês inválido em {texto:?}"))?;
        let dia: u32 = partes[2]
            .parse()
            .map_err(|_| format!("dia inválido em {texto:?}"))?;
        Data::nova(ano, mes, dia)
    }

    /// Dias desde 1970-01-01 (pode ser negativo).
    pub fn dias_epoch(&self) -> i64 {
        let y = if self.mes <= 2 {
            self.ano as i64 - 1
        } else {
            self.ano as i64
        };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400; // [0, 399]
        let mp = if self.mes > 2 {
            self.mes as i64 - 3
        } else {
            self.mes as i64 + 9
        }; // mar=0 .. fev=11
        let doy = (153 * mp + 2) / 5 + self.dia as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn de_dias_epoch(z: i64) -> Data {
        let z = z + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097; // [0, 146096]
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153; // mar=0 .. fev=11
        let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let ano = if mes <= 2 { y + 1 } else { y } as i32;
        Data { ano, mes, dia }
    }

    pub fn somar_dias(&self, n: i64) -> Data {
        Data::de_dias_epoch(self.dias_epoch() + n)
    }

    /// 0 = segunda-feira … 6 = domingo. 1970-01-01 foi quinta-feira.
    pub fn dia_semana(&self) -> usize {
        (self.dias_epoch() + 3).rem_euclid(7) as usize
    }

    pub fn nome_dia_semana(&self) -> &'static str {
        DIAS_SEMANA[self.dia_semana()]
    }

    pub fn nome_mes(&self) -> &'static str {
        MESES[(self.mes - 1) as usize]
    }

    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.ano, self.mes, self.dia)
    }

    /// `20260105` para o ICS.
    pub fn basica(&self) -> String {
        format!("{:04}{:02}{:02}", self.ano, self.mes, self.dia)
    }
}

impl std::fmt::Display for Data {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.iso())
    }
}

/// `HH:MM` -> minutos desde a meia-noite.
pub fn parse_hora(texto: &str) -> Result<u32, String> {
    let t = texto.trim();
    let (h, m) = t
        .split_once(':')
        .ok_or_else(|| format!("hora fora do formato HH:MM: {texto:?}"))?;
    if h.len() != 2 || m.len() != 2 {
        return Err(format!("hora fora do formato HH:MM: {texto:?}"));
    }
    let h: u32 = h.parse().map_err(|_| format!("hora inválida: {texto:?}"))?;
    let m: u32 = m
        .parse()
        .map_err(|_| format!("minuto inválido: {texto:?}"))?;
    if h > 23 || m > 59 {
        return Err(format!("hora fora do dia: {texto:?}"));
    }
    Ok(h * 60 + m)
}

pub fn fmt_hora(minutos: u32) -> String {
    format!("{:02}:{:02}", (minutos / 60) % 24, minutos % 60)
}

/// `090000` para o ICS.
pub fn hora_basica(minutos: u32) -> String {
    format!("{:02}{:02}00", (minutos / 60) % 24, minutos % 60)
}
