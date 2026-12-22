use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct ApiStatus {
    pub status: i64,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub token_need_replace: Option<serde_json::Value>,
}

impl ApiStatus {
    pub fn needs_token_replace(&self) -> bool {
        match &self.token_need_replace {
            Some(serde_json::Value::Bool(b)) => *b,
            Some(serde_json::Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MealTag {
    pub tag_id: u64,
    pub name: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
}

/// Deserializes a JSON object as `HashMap<String, V>`, while tolerating PHP's
/// convention of encoding an empty associative array as `[]`.
pub fn deserialize_php_map<'de, D, V>(deserializer: D) -> Result<HashMap<String, V>, D::Error>
where
    D: Deserializer<'de>,
    V: Deserialize<'de>,
{
    struct PhpMapVisitor<V>(PhantomData<V>);

    impl<'de, V> Visitor<'de> for PhpMapVisitor<V>
    where
        V: Deserialize<'de>,
    {
        type Value = HashMap<String, V>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a map or an empty sequence")
        }

        fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
        where
            M: MapAccess<'de>,
        {
            let mut map = HashMap::with_capacity(access.size_hint().unwrap_or(0));
            while let Some((k, v)) = access.next_entry()? {
                map.insert(k, v);
            }
            Ok(map)
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: SeqAccess<'de>,
        {
            if seq.next_element::<de::IgnoredAny>()?.is_some() {
                return Err(de::Error::custom(
                    "expected an empty array or JSON object for map field",
                ));
            }
            Ok(HashMap::new())
        }
    }

    deserializer.deserialize_any(PhpMapVisitor(PhantomData))
}

pub fn deserialize_opt_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrFloat {
        Float(f64),
        String(String),
    }

    let opt = Option::<StringOrFloat>::deserialize(deserializer)?;
    match opt {
        None => Ok(None),
        Some(StringOrFloat::Float(v)) => Ok(Some(v)),
        Some(StringOrFloat::String(s)) => {
            if s.trim().is_empty() {
                Ok(None)
            } else {
                s.parse::<f64>().map(Some).map_err(de::Error::custom)
            }
        }
    }
}

pub fn deserialize_opt_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrNum {
        String(String),
        Int(i64),
        Uint(u64),
        Float(f64),
    }

    Ok(
        Option::<StringOrNum>::deserialize(deserializer)?.map(|v| match v {
            StringOrNum::String(s) => s,
            StringOrNum::Int(n) => n.to_string(),
            StringOrNum::Uint(n) => n.to_string(),
            StringOrNum::Float(n) => n.to_string(),
        }),
    )
}
