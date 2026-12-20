use crate::{StreamError};

const COUNT_FIELDS: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct StockQuote {
    pub ticker: String,
    pub price: f64,
    pub volume: u32,
    pub timestamp_ms: u64,
}

impl StockQuote {

    pub fn to_write_line(&self) -> String {
        format!("{}|{}|{}|{}", self.ticker, self.price, self.volume, self.timestamp_ms)
    }

    pub fn from_wire_line(line: &str) -> Result<Self, StreamError> {

        let parts: Vec<&str> = line.trim().split('|').collect();
        if parts.len() != COUNT_FIELDS {
            return Err(StreamError::ParseError(
                format!("Не правильное количество полей: {} != {}", parts.len(), COUNT_FIELDS)));
        }

        let ticker = parts[0].to_string();
        let Ok(price) = parts[1].parse::<f64>() else {
           return Err(StreamError::ParseError("Ошибка при обработке цены".into())); 
        };

        let Ok(volume) = parts[2].parse::<u32>() else {
           return Err(StreamError::ParseError("Ошибка при обработке объёма".into())); 
        };

        let Ok(timestamp_ms) = parts[3].parse::<u64>() else {
           return Err(StreamError::ParseError("Ошибка при обработке времени".into())); 
        };

        Ok(Self {ticker, price, volume, timestamp_ms } )
    }
}