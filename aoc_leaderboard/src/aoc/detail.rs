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
        V: Serialize + 'v,
        S: Serializer,
    {
        val.into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect::<HashMap<_, _>>()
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

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use std::convert::Infallible;

    use assert_matches::assert_matches;

    use super::*;

    mod number_as_string {
        use super::*;

        #[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
        struct WithANumber {
            #[serde(with = "crate::aoc::detail::number_as_string")]
            pub num: i32,
        }

        mod serialize {
            use super::*;

            #[test]
            fn serializes_as_string() {
                let v = WithANumber { num: 42 };
                let actual = serde_json::to_string(&v).unwrap();
                let expected = r#"{"num":"42"}"#;
                assert_eq!(actual, expected);
            }
        }

        mod deserialize {
            use super::*;

            #[test]
            fn deserializes_from_string() {
                let s = r#"{"num":"42"}"#;
                let actual: WithANumber = serde_json::from_str(s).unwrap();
                let expected = WithANumber { num: 42 };
                assert_eq!(actual, expected);
            }

            #[test]
            fn does_not_deserialize_from_number() {
                let s = r#"{"num":42}"#;
                let actual = serde_json::from_str::<WithANumber>(s);
                assert_matches!(actual, Err(err) => {
                    assert!(err.is_data());
                    assert!(err.to_string().contains("invalid type: integer `42`, expected a string"));
                });
            }

            #[test]
            fn does_not_deserialize_from_non_numeric_string() {
                let s = r#"{"num":"forty-two"}"#;
                let actual = serde_json::from_str::<WithANumber>(s);
                assert_matches!(actual, Err(err) => {
                    assert!(err.is_data());
                    assert!(err.to_string().contains("invalid value: string \"forty-two\", expected a valid number"));
                });
            }
        }
    }

    mod map_with_number_keys_as_strings {
        use super::*;

        #[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
        struct Point {
            x: i32,
            y: i32,
        }

        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        struct WithAMap {
            #[serde(with = "crate::aoc::detail::map_with_number_keys_as_strings")]
            pub m: HashMap<i32, Point>,
        }

        #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
        struct Undeserializable(pub i32);

        impl FromStr for Undeserializable {
            type Err = Infallible;

            fn from_str(_s: &str) -> Result<Self, Self::Err> {
                unreachable!("cannot deserialize this type, so this should not be called");
            }
        }

        impl<'de> Deserialize<'de> for Undeserializable {
            fn deserialize<D>(_deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                Err(de::Error::custom("cannot deserialize this"))
            }
        }

        #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
        struct WithAnUndeserializableMap {
            m: HashMap<Undeserializable, Point>,
        }

        mod serialize {
            use super::*;

            #[test]
            fn serializes_keys_as_strings() {
                let v = WithAMap { m: [(42, Point { x: 23, y: 11 })].into_iter().collect() };
                let actual = serde_json::to_string(&v).unwrap();
                let expected = r#"{"m":{"42":{"x":23,"y":11}}}"#;
                assert_eq!(actual, expected);
            }
        }

        mod deserialize {
            use super::*;

            #[test]
            fn deserializes_keys_from_strings() {
                let s = r#"{"m":{"42":{"x":23,"y":11}}}"#;
                let actual: WithAMap = serde_json::from_str(s).unwrap();
                let expected = WithAMap { m: [(42, Point { x: 23, y: 11 })].into_iter().collect() };
                assert_eq!(actual, expected);
            }

            #[test]
            fn does_not_deserialize_keys_from_non_numeric_string() {
                let s = r#"{"m":{"forty-two":{"x":23,"y":11}}}"#;
                let actual = serde_json::from_str::<WithAMap>(s);
                assert_matches!(actual, Err(err) => {
                    assert!(err.is_data());
                    assert!(err.to_string().contains("invalid value: string \"forty-two\", expected a valid number"));
                });
            }

            #[test]
            fn fails_if_key_deserialization_fails() {
                let s = r#"{"m":{"42":{"x":23,"y":11}}}"#;
                let actual = serde_json::from_str::<WithAnUndeserializableMap>(s);
                assert_matches!(actual, Err(err) => {
                    assert!(err.is_data());
                    assert!(err.to_string().contains("cannot deserialize this"));
                });
            }
        }
    }
}
