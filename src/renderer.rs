use std::collections::HashSet;

use openapiv3::{Components, ReferenceOr, Schema, SchemaKind, Type};

use crate::{ParsedSpec, ResponseDoc};

pub fn generate_markdown(spec: &ParsedSpec, include_toc: bool, include_schemas: bool) -> String {
    let mut out = String::new();

    out.push_str(&format!("# {}\n\n", spec.title));
    out.push_str(&format!("**Version:** {}\n\n", spec.version));
    if let Some(desc) = &spec.description {
        out.push_str(desc);
        out.push_str("\n\n");
    }

    if include_toc {
        out.push_str("## Table of Contents\n\n");
        for s in &spec.services {
            if s.operations.is_empty() {
                continue;
            }
            let slug = slugify(&s.name);
            out.push_str(&format!("- [{}](#service-{})\n", s.name, slug));
        }
        out.push('\n');
    }

    let mut schema_refs: HashSet<String> = HashSet::new();

    for s in &spec.services {
        if s.operations.is_empty() {
            continue;
        }

        let slug = slugify(&s.name);
        out.push_str(&format!("<a id=\"service-{}\"></a>\n\n", slug));
        out.push_str(&format!("## {} — {}\n\n", s.name, s.description));

        for op in &s.operations {
            let op_id = slugify(&format!("{} {}", op.method, op.path));
            out.push_str(&format!("<a id=\"op-{}\"></a>\n\n", op_id));
            out.push_str(&format!("### {}\n\n", op.summary));
            out.push_str(&format!("`{} {}`\n\n", op.method, op.path));

            if let Some(desc) = &op.description {
                out.push_str(desc);
                out.push_str("\n\n");
            }

            if !op.parameters.is_empty() {
                out.push_str("**Parameters**\n\n");
                out.push_str("| Name | In | Required | Type | Description |\n");
                out.push_str("| --- | --- | --- | --- | --- |\n");
                for p in &op.parameters {
                let required = if p.required { "Yes" } else { "No" };
                let desc = p.description.as_deref().unwrap_or("");
                    out.push_str(&format!(
                        "| `{}` | `{}` | {} | {} | {} |\n",
                        p.name,
                        p.location,
                        required,
                        render_type(&p.schema_type),
                        desc
                    ));
                }
                out.push('\n');
            }

            if let Some(t) = op.request_body.as_deref() {
            out.push_str("**Input (Request Body) JSON**\n\n");
            out.push_str("```jsonc\n");
            let body = jsonc_for_type(t, &spec.components, &mut schema_refs);
            out.push_str(&decorate_empty_jsonc(body, "无字段"));
            out.push_str("\n```\n\n");
            }

            let response = select_primary_response(&op.responses);
            if let Some(r) = response {
            out.push_str(&format!("**Output (Response {}) JSON**\n\n", r.code));
            out.push_str("```jsonc\n");
            let body = jsonc_for_response(r, &spec.components, &mut schema_refs);
            out.push_str(&decorate_empty_jsonc(body, "无字段"));
            out.push_str("\n```\n\n");
        }
        }
    }

    if include_schemas && !schema_refs.is_empty() {
        out.push_str("<a id=\"schemas\"></a>\n\n");
        out.push_str("## Schemas\n\n");

        let mut refs: Vec<String> = schema_refs.into_iter().collect();
        refs.sort();

        for r in refs {
            let name = schema_name_from_ref(&r);
            let slug = slugify(name);
            out.push_str(&format!("<a id=\"schema-{}\"></a>\n", slug));
            out.push_str(&format!("- `{}` — `{}`\n", name, r));
        }
        out.push('\n');
    }

    out
}

fn select_primary_response(responses: &[ResponseDoc]) -> Option<&ResponseDoc> {
    let prefer = ["200", "201", "202", "204"];
    for code in prefer {
        if let Some(r) = responses.iter().find(|r| r.code == code) {
            return Some(r);
        }
    }

    if let Some(r) = responses.iter().find(|r| r.code.starts_with('2')) {
        return Some(r);
    }

    if let Some(r) = responses.iter().find(|r| r.code == "default") {
        return Some(r);
    }

    responses.first()
}


fn jsonc_for_response(
    response: &ResponseDoc,
    components: &Option<Components>,
    schema_refs: &mut HashSet<String>,
) -> String {
    if let Some(t) = response.schema_ref.as_deref() {
        jsonc_for_type(t, components, schema_refs)
    } else {
        "null".to_string()
    }
}

fn jsonc_for_type(
    t: &str,
    components: &Option<Components>,
    schema_refs: &mut HashSet<String>,
) -> String {
    if let Some(r) = as_component_schema_ref(t) {
        schema_refs.insert(r.to_string());
        let mut seen: HashSet<String> = HashSet::new();
        let lines = jsonc_value_for_ref(r, components, 6, &mut seen, schema_refs);
        return lines.join("\n");
    }

    jsonc_inline_value(t)
}

fn jsonc_inline_value(t: &str) -> String {
    match t {
        "string" => "\"string\"".to_string(),
        "integer" => "0".to_string(),
        "number" => "0".to_string(),
        "boolean" => "false".to_string(),
        "array" => "[]".to_string(),
        "object" => "{}".to_string(),
        _ => {
            if t.starts_with("#/components/schemas/") {
                "{}".to_string()
            } else {
                format!("\"{}\"", t)
            }
        }
    }
}

fn render_type(t: &str) -> String {
    if let Some(r) = as_component_schema_ref(t) {
        let name = schema_name_from_ref(r);
        let slug = slugify(name);
        return format!("[`{}`](#schema-{})", name, slug);
    }

    format!("`{}`", t)
}

fn decorate_empty_jsonc(body: String, _placeholder: &str) -> String {
    if is_empty_object(&body) {
        return "{}".to_string();
    }

    body
}

fn is_empty_object(body: &str) -> bool {
    let mut has_open = false;
    let mut has_close = false;

    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed == "{" {
            has_open = true;
            continue;
        }

        if trimmed == "}" {
            has_close = true;
            continue;
        }

        return false;
    }

    has_open && has_close
}

fn jsonc_value_for_ref(
    r: &str,
    components: &Option<Components>,
    depth: usize,
    seen: &mut HashSet<String>,
    schema_refs: &mut HashSet<String>,
) -> Vec<String> {
    if depth == 0 {
        return vec!["{}".to_string()];
    }

    if !seen.insert(r.to_string()) {
        return vec!["{}".to_string()];
    }

    let Some(schema_ref) = resolve_schema_ref(r, components) else {
        return vec!["{}".to_string()];
    };

    jsonc_value_for_schema(schema_ref, components, depth, seen, schema_refs)
}

fn jsonc_value_for_schema(
    schema_ref: &ReferenceOr<Schema>,
    components: &Option<Components>,
    depth: usize,
    seen: &mut HashSet<String>,
    schema_refs: &mut HashSet<String>,
) -> Vec<String> {
    match schema_ref {
        ReferenceOr::Reference { reference } => {
            if let Some(r) = as_component_schema_ref(reference) {
                schema_refs.insert(r.to_string());
                jsonc_value_for_ref(r, components, depth.saturating_sub(1), seen, schema_refs)
            } else {
                vec!["{}".to_string()]
            }
        }
        ReferenceOr::Item(schema) => match &schema.schema_kind {
            SchemaKind::Type(t) => match t {
                Type::String(_) => vec!["\"string\"".to_string()],
                Type::Number(_) => vec!["0".to_string()],
                Type::Integer(_) => vec!["0".to_string()],
                Type::Boolean {} => vec!["false".to_string()],
                Type::Array(arr) => {
                    if depth == 0 {
                        return vec!["[]".to_string()];
                    }

                    let mut lines = vec!["[".to_string()];
                    if let Some(items) = &arr.items {
                        let v =
                            jsonc_value_for_schema_boxed(items, components, depth.saturating_sub(1), seen, schema_refs);
                        if v.len() == 1 {
                            lines.push(format!("  {}", v[0]));
                        } else {
                            lines.push(format!("  {}", v[0]));
                            for l in v.iter().skip(1) {
                                lines.push(format!("  {}", l));
                            }
                        }
                    }
                    lines.push("]".to_string());
                    lines
                }
                Type::Object(obj) => {
                    if depth == 0 {
                        vec!["{}".to_string()]
                    } else {
                        jsonc_object(obj, components, depth.saturating_sub(1), seen, schema_refs)
                    }
                }
            },
            _ => vec!["{}".to_string()],
        },
    }
}

fn jsonc_value_for_schema_boxed(
    schema_ref: &ReferenceOr<Box<Schema>>,
    components: &Option<Components>,
    depth: usize,
    seen: &mut HashSet<String>,
    schema_refs: &mut HashSet<String>,
) -> Vec<String> {
    match schema_ref {
        ReferenceOr::Reference { reference } => {
            if let Some(r) = as_component_schema_ref(reference) {
                schema_refs.insert(r.to_string());
                jsonc_value_for_ref(r, components, depth.saturating_sub(1), seen, schema_refs)
            } else {
                vec!["{}".to_string()]
            }
        }
        ReferenceOr::Item(schema) => jsonc_value_for_schema(
            &ReferenceOr::Item((**schema).clone()),
            components,
            depth,
            seen,
            schema_refs,
        ),
    }
}

fn jsonc_object(
    obj: &openapiv3::ObjectType,
    components: &Option<Components>,
    depth: usize,
    seen: &mut HashSet<String>,
    schema_refs: &mut HashSet<String>,
) -> Vec<String> {
    if depth == 0 {
        return vec!["{}".to_string()];
    }

    let mut lines: Vec<String> = Vec::new();
    lines.push("{".to_string());

    let required: HashSet<&str> = obj.required.iter().map(|s| s.as_str()).collect();
    let mut entries: Vec<(&String, &ReferenceOr<Box<Schema>>)> = obj.properties.iter().collect();
    entries.sort_by(|(a, _), (b, _)| a.cmp(b));

    for (idx, (name, schema)) in entries.iter().enumerate() {
        let is_required = required.contains(name.as_str());
        let req_txt = if is_required { "必填" } else { "可选" };

        let (desc, value_lines) = jsonc_desc_and_value(schema, components, depth, seen, schema_refs);
        if !desc.is_empty() {
            let comment = format!("{} ({})", desc, req_txt);
            lines.push(format!("  // {}", comment));
        }

        let mut field_lines = jsonc_field_lines(name, value_lines);
        let is_last = idx + 1 == entries.len();
        if !is_last {
            if let Some(last) = field_lines.last_mut() {
                last.push(',');
            }
        }
        for l in field_lines {
            lines.push(format!("  {}", l));
        }
    }

    lines.push("}".to_string());
    lines
}

fn jsonc_desc_and_value(
    schema: &ReferenceOr<Box<Schema>>,
    components: &Option<Components>,
    depth: usize,
    seen: &mut HashSet<String>,
    schema_refs: &mut HashSet<String>,
) -> (String, Vec<String>) {
    match schema {
        ReferenceOr::Reference { reference } => {
            let mut desc: Option<String> = None;
            let value = if let Some(r) = as_component_schema_ref(reference) {
                schema_refs.insert(r.to_string());
                if let Some(resolved) = resolve_schema_ref(r, components) {
                    if let ReferenceOr::Item(schema) = resolved {
                        desc = schema
                            .schema_data
                            .description
                            .as_deref()
                            .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "));
                    }
                }
                jsonc_value_for_ref(r, components, depth, seen, schema_refs)
            } else {
                vec!["{}".to_string()]
            };

            let desc = desc.unwrap_or_else(String::new);
            (desc, value)
        }
        ReferenceOr::Item(schema) => {
            let desc = schema
                .schema_data
                .description
                .as_deref()
                .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
                .unwrap_or_else(String::new);
            let value = jsonc_value_for_schema(
                &ReferenceOr::Item((**schema).clone()),
                components,
                depth,
                seen,
                schema_refs,
            );
            (desc, value)
        }
    }
}

fn jsonc_field_lines(name: &str, value_lines: Vec<String>) -> Vec<String> {
    if value_lines.is_empty() {
        return vec![format!("\"{}\": null", name)];
    }

    if value_lines.len() == 1 {
        return vec![format!("\"{}\": {}", name, value_lines[0])];
    }

    let mut lines = Vec::new();
    lines.push(format!("\"{}\": {}", name, value_lines[0]));
    for l in value_lines.iter().skip(1) {
        lines.push(l.clone());
    }
    lines
}

fn resolve_schema_ref<'a>(
    r: &str,
    components: &'a Option<Components>,
) -> Option<&'a ReferenceOr<Schema>> {
    let name = r.strip_prefix("#/components/schemas/")?;
    let c = components.as_ref()?;
    c.schemas.get(name)
}

fn as_component_schema_ref(t: &str) -> Option<&str> {
    if t.starts_with("#/components/schemas/") {
        Some(t)
    } else {
        None
    }
}

fn schema_name_from_ref(r: &str) -> &str {
    r.strip_prefix("#/components/schemas/").unwrap_or(r)
}

fn slugify(name: &str) -> String {
    let mut result = String::new();
    let mut prev_dash = false;

    for ch in name.to_lowercase().chars() {
        if ch.is_alphanumeric() {
            result.push(ch);
            prev_dash = false;
            continue;
        }

        if !prev_dash {
            result.push('-');
            prev_dash = true;
        }
    }

    result.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_basics() {
        assert_eq!(slugify("APIService"), "apiservice");
        assert_eq!(slugify("User Service"), "user-service");
        assert_eq!(slugify("API-Service"), "api-service");
        assert_eq!(slugify("--test--"), "test");
    }
}
