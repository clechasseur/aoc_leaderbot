use std::collections::HashMap;
use std::fmt::Display;
use std::str::FromStr;

use serde::de::{DeserializeOwned, Unexpected};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

pub mod number_as_string {
    use super::*;

    pub fn serialize<T, S>(val: &T, serializer: S) -> Result<S::Ok, S::Error>
    where
        T: Display,
        S: Serializer,
    {
        val.to_string().serialize(serializer)
    }

    pub fn deserialize<'de, T, D>(deserializer: D) -> Result<T, D::Error>
    where
        T: FromStr,
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse()
            .map_err(|_| de::Error::invalid_value(Unexpected::Str(&s), &"a valid number"))
    }
}

pub mod map_with_number_keys_as_strings {
    use super::*;

    pub fn serialize<'m, 'k, 'v, M, K, V, S>(val: &'m M, serializer: S) -> Result<S::Ok, S::Error>
    where
        &'m M: IntoIterator<Item = (&'k K, &'v V)>,
        K: Display + 'k,
        V: Serialize + Clone + 'v,
        S: Serializer,
    {
        val.into_iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect::<HashMap<String, V>>()
            .serialize(serializer)
    }

    pub fn deserialize<'de, M, K, V, D>(deserializer: D) -> Result<M, D::Error>
    where
        M: FromIterator<(K, V)>,
        K: FromStr,
        V: DeserializeOwned,
        D: Deserializer<'de>,
    {
        HashMap::<String, _>::deserialize(deserializer)?
            .into_iter()
            .map(|(k, v)| match k.parse() {
                Ok(k) => Ok((k, v)),
                Err(_) => Err(de::Error::invalid_value(Unexpected::Str(&k), &"a valid number")),
            })
            .collect()
    }
}
