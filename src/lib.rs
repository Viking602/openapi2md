pub mod renderer;

use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use openapiv3::{
    Components, OpenAPI, Operation, Parameter, ParameterSchemaOrContent, PathItem,
    ReferenceOr, RequestBody, Response, Schema, SchemaKind, Type,
};

#[derive(Debug, Clone)]
pub struct Service {
    pub name: String,
    pub description: String,
    pub operations: Vec<OperationDoc>,
}

#[derive(Debug, Clone)]
pub struct ParsedSpec {
    pub title: String,
    pub version: String,
    pub description: Option<String>,
    pub services: Vec<Service>,
    pub components: Option<Components>,
}

#[derive(Debug, Clone)]
pub struct OperationDoc {
    pub method: String,
    pub path: String,
    pub summary: String,
    pub description: Option<String>,
    pub parameters: Vec<ParameterDoc>,
    pub request_body: Option<String>,
    pub responses: Vec<ResponseDoc>,
}

#[derive(Debug, Clone)]
pub struct ParameterDoc {
    pub name: String,
    pub location: String,
    pub required: bool,
    pub schema_type: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ResponseDoc {
    pub code: String,
    pub description: String,
    pub schema_ref: Option<String>,
}

pub fn parse_openapi(path: &Path) -> Result<ParsedSpec, Box<dyn Error>> {
    let content = fs::read_to_string(path)?;
    let openapi: OpenAPI = serde_yaml::from_str(&content)?;

    let OpenAPI {
        info,
        paths,
        tags,
        components,
        ..
    } = openapi;

    let mut services: Vec<Service> = tags
        .iter()
        .map(|tag| Service {
            name: tag.name.clone(),
            description: normalize_description(tag.description.as_deref()),
            operations: Vec::new(),
        })
        .collect();

    let mut service_index: HashMap<String, usize> = HashMap::new();
    for (idx, service) in services.iter().enumerate() {
        service_index.insert(service.name.clone(), idx);
    }

    let mut other = Service {
        name: "Other".to_string(),
        description: "待补充".to_string(),
        operations: Vec::new(),
    };

    for (path, item_ref) in paths.paths.iter() {
        let item = match item_ref {
            ReferenceOr::Item(item) => item,
            ReferenceOr::Reference { .. } => continue,
        };

        let path_params = collect_parameters(&item.parameters, &components);
        for (op_tags, operation_doc) in collect_operations(path, item, &path_params, &components)
        {
            let mut target: Option<usize> = None;
            for tag in op_tags {
                if let Some(index) = service_index.get(&tag).copied() {
                    target = Some(index);
                    break;
                }
            }

            if let Some(index) = target {
                services[index].operations.push(operation_doc);
            } else {
                other.operations.push(operation_doc);
            }
        }
    }

    for service in &mut services {
        service.operations.sort_by(|left, right| {
            (left.path.as_str(), left.method.as_str()).cmp(&(right.path.as_str(), right.method.as_str()))
        });
    }

    if !other.operations.is_empty() {
        other.operations.sort_by(|left, right| {
            (left.path.as_str(), left.method.as_str()).cmp(&(right.path.as_str(), right.method.as_str()))
        });
        services.push(other);
    }

    Ok(ParsedSpec {
        title: info.title,
        version: info.version,
        description: normalize_description_opt(info.description.as_deref()),
        services,
        components,
    })
}

fn collect_operations(
    path: &str,
    item: &PathItem,
    path_params: &[ParameterDoc],
    components: &Option<Components>,
) -> Vec<(Vec<String>, OperationDoc)> {
    let mut operations = Vec::new();

    let mut push_operation = |method: &str, operation: &Operation| {
        let mut parameters = path_params.to_vec();
        parameters.extend(collect_parameters(&operation.parameters, components));

        let operation_doc = OperationDoc {
            method: method.to_uppercase(),
            path: path.to_string(),
            summary: normalize_description(operation.summary.as_deref()),
            description: normalize_description_opt(operation.description.as_deref()),
            parameters,
            request_body: operation.request_body.as_ref().and_then(|body| match body {
                ReferenceOr::Item(body) => schema_ref_from_request_body(body),
                ReferenceOr::Reference { reference } => Some(reference.clone()),
            }),
            responses: collect_responses(&operation.responses),
        };

        let tags = operation.tags.clone();
        operations.push((tags, operation_doc));
    };

    if let Some(operation) = &item.get {
        push_operation("get", operation);
    }
    if let Some(operation) = &item.put {
        push_operation("put", operation);
    }
    if let Some(operation) = &item.post {
        push_operation("post", operation);
    }
    if let Some(operation) = &item.delete {
        push_operation("delete", operation);
    }
    if let Some(operation) = &item.options {
        push_operation("options", operation);
    }
    if let Some(operation) = &item.head {
        push_operation("head", operation);
    }
    if let Some(operation) = &item.patch {
        push_operation("patch", operation);
    }
    if let Some(operation) = &item.trace {
        push_operation("trace", operation);
    }

    operations
}

fn collect_parameters(
    params: &[ReferenceOr<Parameter>],
    components: &Option<Components>,
) -> Vec<ParameterDoc> {
    let mut result = Vec::new();

    for param_ref in params {
        if let Some(param_doc) = parameter_doc_from_ref(param_ref, components) {
            result.push(param_doc);
        }
    }

    result
}

fn parameter_doc_from_ref(
    param_ref: &ReferenceOr<Parameter>,
    components: &Option<Components>,
) -> Option<ParameterDoc> {
    match param_ref {
        ReferenceOr::Item(param) => Some(parameter_doc_from_param(param)),
        ReferenceOr::Reference { reference } => {
            if let Some(components) = components {
                if let Some(resolved) = resolve_parameter_ref(reference, components) {
                    return Some(resolved);
                }
            }

            Some(ParameterDoc {
                name: reference.clone(),
                location: "ref".to_string(),
                required: false,
                schema_type: "ref".to_string(),
                description: None,
            })
        }
    }
}

fn resolve_parameter_ref(reference: &str, components: &Components) -> Option<ParameterDoc> {
    let prefix = "#/components/parameters/";
    let name = reference.strip_prefix(prefix)?;
    let param_ref = components.parameters.get(name)?;
    match param_ref {
        ReferenceOr::Item(param) => Some(parameter_doc_from_param(param)),
        ReferenceOr::Reference { reference } => Some(ParameterDoc {
            name: reference.clone(),
            location: "ref".to_string(),
            required: false,
            schema_type: "ref".to_string(),
            description: None,
        }),
    }
}

fn parameter_doc_from_param(param: &Parameter) -> ParameterDoc {
    match param {
        Parameter::Query { parameter_data, .. } => ParameterDoc {
            name: parameter_data.name.clone(),
            location: "query".to_string(),
            required: parameter_data.required,
            schema_type: schema_type_from_parameter_data(parameter_data),
            description: normalize_description_opt(parameter_data.description.as_deref()),
        },
        Parameter::Header { parameter_data, .. } => ParameterDoc {
            name: parameter_data.name.clone(),
            location: "header".to_string(),
            required: parameter_data.required,
            schema_type: schema_type_from_parameter_data(parameter_data),
            description: normalize_description_opt(parameter_data.description.as_deref()),
        },
        Parameter::Path { parameter_data, .. } => ParameterDoc {
            name: parameter_data.name.clone(),
            location: "path".to_string(),
            required: true,
            schema_type: schema_type_from_parameter_data(parameter_data),
            description: normalize_description_opt(parameter_data.description.as_deref()),
        },
        Parameter::Cookie { parameter_data, .. } => ParameterDoc {
            name: parameter_data.name.clone(),
            location: "cookie".to_string(),
            required: parameter_data.required,
            schema_type: schema_type_from_parameter_data(parameter_data),
            description: normalize_description_opt(parameter_data.description.as_deref()),
        },
    }
}

fn schema_type_from_parameter_data(parameter_data: &openapiv3::ParameterData) -> String {
    match &parameter_data.format {
        ParameterSchemaOrContent::Schema(schema_ref) => schema_ref_to_type(schema_ref),
        ParameterSchemaOrContent::Content(_) => "object".to_string(),
    }
}

fn schema_ref_from_request_body(request_body: &RequestBody) -> Option<String> {
    if let Some(media) = request_body.content.get("application/json") {
        if let Some(schema_ref) = &media.schema {
            return Some(schema_ref_to_type(schema_ref));
        }
    }
    None
}

fn collect_responses(responses: &openapiv3::Responses) -> Vec<ResponseDoc> {
    let mut result = Vec::new();

    for (code, response_ref) in responses.responses.iter() {
        if let Some(response_doc) = response_doc_from_ref(code.to_string(), response_ref) {
            result.push(response_doc);
        }
    }

    if let Some(default_ref) = &responses.default {
        if let Some(response_doc) = response_doc_from_ref("default".to_string(), default_ref) {
            result.push(response_doc);
        }
    }

    result
}

fn response_doc_from_ref(code: String, response_ref: &ReferenceOr<Response>) -> Option<ResponseDoc> {
    match response_ref {
        ReferenceOr::Item(response) => Some(ResponseDoc {
            code,
            description: normalize_description(Some(&response.description)),
            schema_ref: schema_ref_from_response(response),
        }),
        ReferenceOr::Reference { reference } => Some(ResponseDoc {
            code,
            description: "待补充".to_string(),
            schema_ref: Some(reference.clone()),
        }),
    }
}

fn schema_ref_from_response(response: &Response) -> Option<String> {
    if let Some(media) = response.content.get("application/json") {
        if let Some(schema_ref) = &media.schema {
            return Some(schema_ref_to_type(schema_ref));
        }
    }
    None
}

fn schema_ref_to_type(schema_ref: &ReferenceOr<Schema>) -> String {
    match schema_ref {
        ReferenceOr::Reference { reference } => reference.clone(),
        ReferenceOr::Item(schema) => match &schema.schema_kind {
            SchemaKind::Type(schema_type) => match schema_type {
                Type::String(_) => "string".to_string(),
                Type::Number(_) => "number".to_string(),
                Type::Integer(_) => "integer".to_string(),
                Type::Boolean {} => "boolean".to_string(),
                Type::Array(_) => "array".to_string(),
                Type::Object(_) => "object".to_string(),
            },
            _ => "object".to_string(),
        },
    }
}

fn normalize_description(description: Option<&str>) -> String {
    match description {
        Some(text) if !text.trim().is_empty() => text.split_whitespace().collect::<Vec<_>>().join(" "),
        _ => "待补充".to_string(),
    }
}

fn normalize_description_opt(description: Option<&str>) -> Option<String> {
    let text = description?.trim();
    if text.is_empty() {
        return None;
    }
    Some(text.split_whitespace().collect::<Vec<_>>().join(" "))
}
