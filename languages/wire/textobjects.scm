; Hardware and functions: `af` / `if`, `]m` / `[m`
(module_item
  body: (_
    "{"
    (_)* @function.inside
    "}")) @function.around

(pipeline_item
  body: (_
    "{"
    (_)* @function.inside
    "}")) @function.around

(function_item
  body: (_
    "{"
    (_)* @function.inside
    "}")) @function.around

(extern_module_item) @function.around

; Type-like declarations: `ac` / `ic`, `]]` / `[[`
(struct_item
  body: (_
    "{"
    (_)* @class.inside
    "}")) @class.around

(enum_item
  body: (_
    "{"
    (_)* @class.inside
    "}")) @class.around

(interface_item
  body: (_
    "{"
    (_)* @class.inside
    "}")) @class.around

(domain_item
  body: (_
    "{"
    (_)* @class.inside
    "}")) @class.around

[
  (line_comment)
  (block_comment)
  (doc_comment)
] @comment.around
