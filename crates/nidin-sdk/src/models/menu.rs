use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{NidinError, Result};
use crate::models::common::deserialize_php_map;

const EDGE_PRODUCT: i64 = 1;
const EDGE_OPTION: i64 = 2;
const EDGE_ADJUST: i64 = 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuVersionInfo {
    pub stamp: u64,
    pub time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuVersionResponse {
    pub menu_id: u64,
    pub version: MenuVersionInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuMeta {
    pub menu_id: u64,
    pub version: MenuVersionInfo,
    #[serde(default)]
    pub is_classified: u8,
    #[serde(default)]
    pub vendor_custom_class_ids: Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawOnShelfMenuResponse {
    pub menu: RawOnShelfMenu,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawSchemaSection {
    #[serde(default, deserialize_with = "deserialize_php_map")]
    pub schema: HashMap<String, usize>,
    #[serde(default, deserialize_with = "deserialize_php_map")]
    pub data: HashMap<String, Vec<Value>>,
    #[serde(default, deserialize_with = "deserialize_php_map")]
    pub edge_schema: HashMap<String, usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawOnShelfMenu {
    pub meta: MenuMeta,
    pub category_list_json: RawSchemaSection,
    pub product_list_json: RawSchemaSection,
    pub block_list_json: RawSchemaSection,
    pub adjust_list_json: RawSchemaSection,
    pub option_list_json: RawSchemaSection,
    pub combine_list_json: RawSchemaSection,
    pub group_list_json: RawSchemaSection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuCategory {
    pub product_id: u64,
    pub sort: i64,
    pub name: String,
    pub description: Option<String>,
    pub is_enable: bool,
    pub is_visible: bool,
    pub category_list: Vec<u64>,
    pub product_list: Vec<u64>,
    pub vendor_custom_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuProduct {
    pub product_id: u64,
    pub sort: i64,
    pub name: String,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub price_type: Option<i64>,
    pub calorie: Option<f64>,
    pub product_type: Option<i64>,
    pub sub_type: Option<i64>,
    pub is_mandatory: bool,
    pub min_limit: i64,
    pub max_limit: i64,
    pub default_num: i64,
    pub is_common: bool,
    pub is_default: bool,
    pub is_enable: bool,
    pub is_visible: bool,
    pub block_list: Vec<u64>,
    pub product_list: Vec<u64>,
    pub adjust_list: Vec<u64>,
    pub combine_list: Vec<u64>,
    pub vendor_custom_id: Option<String>,
    pub group_id: u64,
    pub group_item_id: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuBlock {
    pub product_id: u64,
    pub sort: i64,
    pub name: String,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub price_type: Option<i64>,
    pub is_mandatory: bool,
    pub min_limit: i64,
    pub max_limit: i64,
    pub is_enable: bool,
    pub is_visible: bool,
    pub product_list: Vec<u64>,
    pub vendor_custom_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuAdjust {
    pub product_id: u64,
    pub sort: i64,
    pub name: String,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub price_type: Option<i64>,
    pub sub_type: Option<i64>,
    pub is_mandatory: bool,
    pub min_limit: i64,
    pub max_limit: i64,
    pub default_num: i64,
    pub is_common: bool,
    pub is_default: bool,
    pub is_enable: bool,
    pub is_visible: bool,
    pub option_list: Vec<u64>,
    pub vendor_custom_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuOption {
    pub product_id: u64,
    pub sort: i64,
    pub name: String,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub price_type: Option<i64>,
    pub calorie: Option<f64>,
    pub sub_type: Option<i64>,
    pub is_mandatory: bool,
    pub min_limit: i64,
    pub max_limit: i64,
    pub default_num: i64,
    pub is_common: bool,
    pub is_default: bool,
    pub is_enable: bool,
    pub is_visible: bool,
    pub adjust_id: u64,
    pub vendor_custom_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuEdge {
    pub product_id: u64,
    pub sort: i64,
    pub price: Option<f64>,
    pub product_type: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuCombine {
    pub combine_id: u64,
    pub name: String,
    pub price: Option<f64>,
    pub price_type: Option<i64>,
    pub is_common: bool,
    pub edge_list: Vec<MenuEdge>,
    pub common_list: Value,
}

impl MenuCombine {
    pub fn product_price(&self) -> Option<f64> {
        self.price.or_else(|| {
            self.edge_list
                .iter()
                .filter(|e| e.product_type == EDGE_PRODUCT)
                .find_map(|e| e.price)
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuGroup {
    pub group_id: u64,
    pub name: String,
    pub sub_name: Option<String>,
    pub item_list: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnShelfMenu {
    pub meta: MenuMeta,
    pub categories: Vec<MenuCategory>,
    pub products: HashMap<u64, MenuProduct>,
    pub blocks: HashMap<u64, MenuBlock>,
    pub adjusts: HashMap<u64, MenuAdjust>,
    pub options: HashMap<u64, MenuOption>,
    pub combines: HashMap<u64, MenuCombine>,
    pub groups: HashMap<u64, MenuGroup>,
}

impl OnShelfMenu {
    pub fn category_products(&self, category: &MenuCategory) -> Vec<&MenuProduct> {
        category
            .product_list
            .iter()
            .filter_map(|id| self.products.get(id))
            .collect()
    }

    pub fn product_combines(&self, product: &MenuProduct) -> Vec<&MenuCombine> {
        product
            .combine_list
            .iter()
            .filter_map(|id| self.combines.get(id))
            .collect()
    }

    pub fn combine_options(&self, combine: &MenuCombine) -> Vec<(&MenuOption, Option<f64>)> {
        let edges = |product_type| {
            combine
                .edge_list
                .iter()
                .filter(move |e| e.product_type == product_type)
        };
        let mut options: Vec<_> = edges(EDGE_OPTION)
            .filter_map(|e| {
                let option = self.options.get(&e.product_id)?;
                Some((option, e.price.or(option.price)))
            })
            .collect();
        let mut seen: HashSet<u64> = options.iter().map(|(o, _)| o.product_id).collect();
        options.extend(
            edges(EDGE_ADJUST)
                .filter_map(|e| self.adjusts.get(&e.product_id))
                .flat_map(|adj| &adj.option_list)
                .filter_map(|id| self.options.get(id))
                .filter(|o| seen.insert(o.product_id))
                .map(|o| (o, o.price)),
        );
        options
    }

    pub fn product_blocks(&self, product: &MenuProduct) -> Vec<(&MenuBlock, Vec<&MenuProduct>)> {
        product
            .block_list
            .iter()
            .filter_map(|id| {
                let block = self.blocks.get(id)?;
                let products = block
                    .product_list
                    .iter()
                    .filter_map(|id| self.products.get(id))
                    .collect();
                Some((block, products))
            })
            .collect()
    }

    pub fn product_adjusts(&self, product: &MenuProduct) -> Vec<(&MenuAdjust, Vec<&MenuOption>)> {
        product
            .adjust_list
            .iter()
            .filter_map(|adj_id| {
                let adj = self.adjusts.get(adj_id)?;
                let mut opts: Vec<&MenuOption> = adj
                    .option_list
                    .iter()
                    .filter_map(|opt_id| self.options.get(opt_id))
                    .collect();
                opts.sort_by_key(|o| o.sort);
                Some((adj, opts))
            })
            .collect()
    }
}

struct RowReader<'a> {
    schema: &'a HashMap<String, usize>,
    row: &'a [Value],
}

impl<'a> RowReader<'a> {
    fn get(&self, key: &str) -> Option<&'a Value> {
        let &idx = self.schema.get(key)?;
        self.row.get(idx)
    }

    fn u64_or(&self, key: &str, default: u64) -> u64 {
        self.get(key).and_then(Value::as_u64).unwrap_or(default)
    }

    fn req_u64(&self, key: &str) -> Result<u64> {
        self.get(key)
            .and_then(Value::as_u64)
            .ok_or_else(|| NidinError::InvalidMenu(format!("missing u64 field `{key}`")))
    }

    fn i64_or(&self, key: &str, default: i64) -> i64 {
        self.get(key).and_then(Value::as_i64).unwrap_or(default)
    }

    fn opt_i64(&self, key: &str) -> Option<i64> {
        self.get(key).and_then(Value::as_i64)
    }

    fn opt_f64(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(|v| {
            v.as_f64()
                .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
        })
    }

    fn bool_or(&self, key: &str, default: bool) -> bool {
        self.get(key)
            .and_then(|v| v.as_bool().or_else(|| v.as_i64().map(|n| n != 0)))
            .unwrap_or(default)
    }

    fn string_or_empty(&self, key: &str) -> String {
        self.get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    }

    fn opt_string(&self, key: &str) -> Option<String> {
        self.get(key)
            .and_then(Value::as_str)
            .map(ToString::to_string)
    }

    fn u64_vec(&self, key: &str) -> Vec<u64> {
        self.get(key)
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(Value::as_u64).collect())
            .unwrap_or_default()
    }

    fn value_or_null(&self, key: &str) -> Value {
        self.get(key).cloned().unwrap_or(Value::Null)
    }
}

impl TryFrom<RawOnShelfMenu> for OnShelfMenu {
    type Error = NidinError;

    fn try_from(raw: RawOnShelfMenu) -> Result<Self> {
        let mut categories = Vec::with_capacity(raw.category_list_json.data.len());
        for row in raw.category_list_json.data.values() {
            let r = RowReader {
                schema: &raw.category_list_json.schema,
                row,
            };
            categories.push(MenuCategory {
                product_id: r.req_u64("product_id")?,
                sort: r.i64_or("sort", 0),
                name: r.string_or_empty("name"),
                description: r.opt_string("description"),
                is_enable: r.bool_or("is_enable", true),
                is_visible: r.bool_or("is_visible", true),
                category_list: r.u64_vec("category_list"),
                product_list: r.u64_vec("product_list"),
                vendor_custom_id: r.opt_string("vendor_custom_id"),
            });
        }
        categories.sort_by_key(|c| c.sort);

        let mut products = HashMap::with_capacity(raw.product_list_json.data.len());
        for row in raw.product_list_json.data.values() {
            let r = RowReader {
                schema: &raw.product_list_json.schema,
                row,
            };
            let id = r.req_u64("product_id")?;
            products.insert(
                id,
                MenuProduct {
                    product_id: id,
                    sort: r.i64_or("sort", 0),
                    name: r.string_or_empty("name"),
                    description: r.opt_string("description"),
                    price: r.opt_f64("price"),
                    price_type: r.opt_i64("price_type"),
                    calorie: r.opt_f64("calorie"),
                    product_type: r.opt_i64("type"),
                    sub_type: r.opt_i64("sub_type"),
                    is_mandatory: r.bool_or("is_mandatory", false),
                    min_limit: r.i64_or("min_limit", 0),
                    max_limit: r.i64_or("max_limit", 0),
                    default_num: r.i64_or("default_num", 0),
                    is_common: r.bool_or("is_common", false),
                    is_default: r.bool_or("is_default", false),
                    is_enable: r.bool_or("is_enable", true),
                    is_visible: r.bool_or("is_visible", true),
                    block_list: r.u64_vec("block_list"),
                    product_list: r.u64_vec("product_list"),
                    adjust_list: r.u64_vec("adjust_list"),
                    combine_list: r.u64_vec("combine_list"),
                    vendor_custom_id: r.opt_string("vendor_custom_id"),
                    group_id: r.u64_or("group_id", 0),
                    group_item_id: r.u64_or("group_item_id", 0),
                },
            );
        }

        let mut blocks = HashMap::with_capacity(raw.block_list_json.data.len());
        for row in raw.block_list_json.data.values() {
            let r = RowReader {
                schema: &raw.block_list_json.schema,
                row,
            };
            let id = r.req_u64("product_id")?;
            blocks.insert(
                id,
                MenuBlock {
                    product_id: id,
                    sort: r.i64_or("sort", 0),
                    name: r.string_or_empty("name"),
                    description: r.opt_string("description"),
                    price: r.opt_f64("price"),
                    price_type: r.opt_i64("price_type"),
                    is_mandatory: r.bool_or("is_mandatory", false),
                    min_limit: r.i64_or("min_limit", 0),
                    max_limit: r.i64_or("max_limit", 0),
                    is_enable: r.bool_or("is_enable", true),
                    is_visible: r.bool_or("is_visible", true),
                    product_list: r.u64_vec("product_list"),
                    vendor_custom_id: r.opt_string("vendor_custom_id"),
                },
            );
        }

        let mut adjusts = HashMap::with_capacity(raw.adjust_list_json.data.len());
        for row in raw.adjust_list_json.data.values() {
            let r = RowReader {
                schema: &raw.adjust_list_json.schema,
                row,
            };
            let id = r.req_u64("product_id")?;
            adjusts.insert(
                id,
                MenuAdjust {
                    product_id: id,
                    sort: r.i64_or("sort", 0),
                    name: r.string_or_empty("name"),
                    description: r.opt_string("description"),
                    price: r.opt_f64("price"),
                    price_type: r.opt_i64("price_type"),
                    sub_type: r.opt_i64("sub_type"),
                    is_mandatory: r.bool_or("is_mandatory", false),
                    min_limit: r.i64_or("min_limit", 0),
                    max_limit: r.i64_or("max_limit", 0),
                    default_num: r.i64_or("default_num", 0),
                    is_common: r.bool_or("is_common", false),
                    is_default: r.bool_or("is_default", false),
                    is_enable: r.bool_or("is_enable", true),
                    is_visible: r.bool_or("is_visible", true),
                    option_list: r.u64_vec("option_list"),
                    vendor_custom_id: r.opt_string("vendor_custom_id"),
                },
            );
        }

        let mut options = HashMap::with_capacity(raw.option_list_json.data.len());
        for row in raw.option_list_json.data.values() {
            let r = RowReader {
                schema: &raw.option_list_json.schema,
                row,
            };
            let id = r.req_u64("product_id")?;
            options.insert(
                id,
                MenuOption {
                    product_id: id,
                    sort: r.i64_or("sort", 0),
                    name: r.string_or_empty("name"),
                    description: r.opt_string("description"),
                    price: r.opt_f64("price"),
                    price_type: r.opt_i64("price_type"),
                    calorie: r.opt_f64("calorie"),
                    sub_type: r.opt_i64("sub_type"),
                    is_mandatory: r.bool_or("is_mandatory", false),
                    min_limit: r.i64_or("min_limit", 0),
                    max_limit: r.i64_or("max_limit", 0),
                    default_num: r.i64_or("default_num", 0),
                    is_common: r.bool_or("is_common", false),
                    is_default: r.bool_or("is_default", false),
                    is_enable: r.bool_or("is_enable", true),
                    is_visible: r.bool_or("is_visible", true),
                    adjust_id: r.u64_or("adjust_id", 0),
                    vendor_custom_id: r.opt_string("vendor_custom_id"),
                },
            );
        }

        let mut combines = HashMap::with_capacity(raw.combine_list_json.data.len());
        for row in raw.combine_list_json.data.values() {
            let r = RowReader {
                schema: &raw.combine_list_json.schema,
                row,
            };
            let id = r.req_u64("combine_id")?;
            let mut edge_list = r
                .get("edge_list")
                .and_then(Value::as_object)
                .into_iter()
                .flat_map(|edges| edges.values())
                .filter_map(Value::as_array)
                .map(|row| {
                    let e = RowReader {
                        schema: &raw.combine_list_json.edge_schema,
                        row,
                    };
                    Ok(MenuEdge {
                        product_id: e.req_u64("product_id")?,
                        sort: e.i64_or("sort", 0),
                        price: e.opt_f64("price"),
                        product_type: e.i64_or("product_type", 0),
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            edge_list.sort_by_key(|e| e.sort);
            combines.insert(
                id,
                MenuCombine {
                    combine_id: id,
                    name: r.string_or_empty("name"),
                    price: r.opt_f64("price"),
                    price_type: r.opt_i64("price_type"),
                    is_common: r.bool_or("is_common", false),
                    edge_list,
                    common_list: r.value_or_null("common_list"),
                },
            );
        }

        let mut groups = HashMap::with_capacity(raw.group_list_json.data.len());
        for row in raw.group_list_json.data.values() {
            let r = RowReader {
                schema: &raw.group_list_json.schema,
                row,
            };
            let id = r.req_u64("group_id")?;
            groups.insert(
                id,
                MenuGroup {
                    group_id: id,
                    name: r.string_or_empty("name"),
                    sub_name: r.opt_string("sub_name"),
                    item_list: r.value_or_null("item_list"),
                },
            );
        }

        Ok(Self {
            meta: raw.meta,
            categories,
            products,
            blocks,
            adjusts,
            options,
            combines,
            groups,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductImageItem {
    #[serde(default)]
    pub item_id: Option<u64>,
    #[serde(default)]
    pub sort: Option<i64>,
    pub url: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductImageEntry {
    #[serde(default)]
    pub main_image: Option<ProductImageItem>,
    #[serde(default)]
    pub sub_image_list: Vec<ProductImageItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductImagesResponse {
    #[serde(default, deserialize_with = "deserialize_php_map")]
    pub product_list: HashMap<String, ProductImageEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductSettingEntry {
    #[serde(default)]
    pub alias_list: Vec<String>,
    #[serde(default)]
    pub description_list: Vec<String>,
    #[serde(default)]
    pub warning_list: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductSettingsResponse {
    #[serde(default, deserialize_with = "deserialize_php_map")]
    pub product_list: HashMap<String, ProductSettingEntry>,
}
