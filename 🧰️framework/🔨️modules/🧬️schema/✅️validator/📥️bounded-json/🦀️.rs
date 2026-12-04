//! 📦️ Decodes a complete caller-bounded in-memory JSON frame through the shared lexer.

use semio_framework_pack_json::{JsonError, Lexer, Object, Token, Value, MAX_DEPTH};
use semio_framework_value::{ValueError, ValueRefusalKind};

/// 📏️ Bounds already buffered JSON by total bytes, nesting and entries per container.
#[derive(Clone, Copy)]
pub struct JsonBufferBounds {
    pub maximum_bytes: usize,
    pub maximum_depth: u32,
    pub maximum_entries: usize,
}

impl JsonBufferBounds {
    /// 📏️ Uses the format's depth limit when the caller already bounds the full document.
    pub fn for_bytes(maximum_bytes: usize) -> Self {
        Self { maximum_bytes, maximum_depth: MAX_DEPTH, maximum_entries: maximum_bytes }
    }
}

struct Reader<'a> {
    lexer: Lexer<'a>,
    input: &'a str,
    bounds: JsonBufferBounds,
    cancelled: &'a dyn Fn() -> bool,
}

impl Reader<'_> {
    fn checkpoint(&self) -> Result<(), JsonError> {
        if (self.cancelled)() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "JSON buffer decode cancelled").into());
        }
        Ok(())
    }

    fn next(&mut self) -> Result<Option<Token>, JsonError> {
        self.checkpoint()?;
        self.lexer.next_token()
    }

    fn unexpected(&self) -> JsonError {
        let offset = self.lexer.position();
        JsonError::UnexpectedByte { found: self.input.as_bytes().get(offset).copied().unwrap_or_default(), offset }
    }

    fn reserve_entry(&self, entries: usize) -> Result<(), JsonError> {
        if entries >= self.bounds.maximum_entries {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "JSON buffer container exceeds its entry limit").into());
        }
        Ok(())
    }

    fn value(&mut self, token: Token, depth: u32) -> Result<Value, JsonError> {
        if matches!(token, Token::ArrayStart | Token::ObjectStart) && depth >= self.bounds.maximum_depth {
            return Err(JsonError::MaxDepthExceeded(self.bounds.maximum_depth));
        }
        Ok(match token {
            Token::ObjectStart => self.object(depth + 1)?,
            Token::ArrayStart => self.array(depth + 1)?,
            Token::Null => Value::Null,
            Token::True => Value::Bool(true),
            Token::False => Value::Bool(false),
            Token::String(value) => Value::String(value),
            Token::Number(value) => Value::Number(value),
            _ => return Err(self.unexpected()),
        })
    }

    fn object(&mut self, depth: u32) -> Result<Value, JsonError> {
        let mut fields = Object::new();
        let mut offset = self.lexer.position();
        let mut token = self.next()?.ok_or(JsonError::UnexpectedEof)?;
        if token == Token::ObjectEnd { return Ok(Value::Object(fields)); }
        loop {
            self.reserve_entry(fields.len())?;
            let Token::String(name) = token else { return Err(self.unexpected()); };
            if self.next()? != Some(Token::Colon) { return Err(self.unexpected()); }
            token = self.next()?.ok_or(JsonError::UnexpectedEof)?;
            fields.insert_unique(name,self.value(token, depth)?).map_err(|name|JsonError::DuplicateMember { name, offset })?;
            match self.next()? {
                Some(Token::ObjectEnd) => return Ok(Value::Object(fields)),
                Some(Token::Comma) => {
                    offset = self.lexer.position();
                    token = self.next()?.ok_or(JsonError::UnexpectedEof)?;
                }
                None => return Err(JsonError::UnexpectedEof),
                _ => return Err(self.unexpected()),
            }
        }
    }

    fn array(&mut self, depth: u32) -> Result<Value, JsonError> {
        let mut rows = Vec::new();
        let mut token = self.next()?.ok_or(JsonError::UnexpectedEof)?;
        if token == Token::ArrayEnd { return Ok(Value::Array(rows)); }
        loop {
            self.reserve_entry(rows.len())?;
            rows.push(self.value(token, depth)?);
            match self.next()? {
                Some(Token::ArrayEnd) => return Ok(Value::Array(rows)),
                Some(Token::Comma) => token = self.next()?.ok_or(JsonError::UnexpectedEof)?,
                None => return Err(JsonError::UnexpectedEof),
                _ => return Err(self.unexpected()),
            }
        }
    }
}

/// 🔎️ Parses a bounded complete buffered record with unique ordered object members.
pub fn parse_bounded_buffer(input: &str, mut bounds: JsonBufferBounds, cancelled: &dyn Fn() -> bool) -> Result<Value, JsonError> {
    if input.len() > bounds.maximum_bytes {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "JSON buffer exceeds its byte limit").into());
    }
    bounds.maximum_depth = bounds.maximum_depth.min(MAX_DEPTH);
    let mut reader = Reader { lexer: Lexer::new(input), input, bounds, cancelled };
    let token = reader.next()?.ok_or(JsonError::UnexpectedEof)?;
    let value = reader.value(token, 0)?;
    let offset = reader.lexer.position();
    if reader.next()?.is_some() { return Err(JsonError::TrailingData(offset)); }
    Ok(value)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
