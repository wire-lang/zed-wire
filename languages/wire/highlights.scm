; Zed resolves overlapping captures in favour of later patterns,
; so generic captures come first and specific ones after.

(identifier) @variable
(type_identifier) @type
(field_identifier) @property

; Types

(generic_type
  type: (type_identifier) @type.builtin
  (#any-of? @type.builtin "u" "s"))

(generic_type
  type: (type_identifier) @type.builtin
  (#eq? @type.builtin "Index"))

((type_identifier) @type.builtin
  (#any-of? @type.builtin "bool" "uint" "int" "str" "clock" "reset"))

(unit_type) @type.builtin

(type_parameter name: (type_identifier) @type)
(domain_parameter name: (type_identifier) @type)

; Domains: `@Sys`, `domain Sys`
(domain_item name: (type_identifier) @label)
(domain_annotation name: (type_identifier) @label)
(domain_type domain: (type_identifier) @label)
(domain_parameter name: (type_identifier) @label)

; Bare identifiers in width position (`u<W>`) are usually const params.
(type_arguments
  (type_identifier) @constant
  (#match? @constant "^_*[A-Z][A-Z0-9_]*$"))

; Declarations

(module_item name: (type_identifier) @type)
(extern_module_item name: (type_identifier) @type)
(interface_item name: (type_identifier) @type)
(struct_item name: (type_identifier) @type)
(enum_item name: (type_identifier) @enum)
(enum_variant name: (identifier) @variant)

(function_item name: (identifier) @function)
(pipeline_item name: (identifier) @function)

(parameter name: (identifier) @variable.parameter)
(const_parameter name: (identifier) @constant)
(port name: (identifier) @variable.parameter)

(const_item name: (identifier) @constant)
(reg_declaration name: (identifier) @variable.special)
(mem_declaration name: (identifier) @variable.special)

(clock_field signal: (identifier) @variable.parameter)
(reset_field signal: (identifier) @variable.parameter)
(domain_property name: (field_identifier) @property)

(named_argument name: (identifier) @variable.parameter)
(field_pattern name: (field_identifier) @property)

; Calls and paths

(call_expression function: (identifier) @function)
(call_expression
  function: (scoped_identifier name: (identifier) @function))
(call_expression
  function: (field_expression field: (field_identifier) @function))
(generic_function function: (identifier) @function)
(generic_function
  function: (scoped_identifier name: (identifier) @function))
(generic_function
  function: (field_expression field: (field_identifier) @function))

; Module instantiation: `Counter::<8>(...)`, `Alu(...)`
((call_expression function: (identifier) @type)
  (#match? @type "^[A-Z]"))
((generic_function function: (identifier) @type)
  (#match? @type "^[A-Z]"))

(scoped_identifier path: (identifier) @type
  (#match? @type "^[A-Z]"))
(scoped_identifier
  path: (identifier) @type
  name: (identifier) @variant
  (#match? @type "^[A-Z]"))

(struct_expression name: (type_identifier) @type)
(tuple_struct_pattern type: (identifier) @type)
(struct_pattern type: (identifier) @type)

(attribute name: (identifier) @attribute)

; The next-state of a register.
(field_expression field: (field_identifier) @variable.special
  (#eq? @variable.special "next"))

; All-caps names are constants.
((identifier) @constant
  (#match? @constant "^_*[A-Z][A-Z0-9_]*$"))

; Literals

(integer_literal) @number
(negative_literal) @number
(bit_pattern) @number
(boolean_literal) @boolean
(dontcare) @constant.builtin
(string_literal) @string
(escape_sequence) @string.escape
(wildcard_pattern) @variable.special
(inferred_argument) @variable.special

; Comments

(line_comment) @comment
(block_comment) @comment
(doc_comment) @comment.doc

; Keywords

[
  "use"
  "as"
  "const"
  "type"
  "domain"
  "struct"
  "enum"
  "interface"
  "module"
  "extern"
  "pipeline"
  "latency"
  "fn"
  "let"
  "reg"
  "mem"
  "comb"
  "stage"
  "flip"
  "clock"
  "reset"
  "none"
] @keyword

[
  "if"
  "else"
  "match"
  "for"
  "in"
  "return"
] @keyword

[
  "assert"
  "assume"
  "cover"
] @keyword

(visibility) @keyword
(port_direction) @keyword
(reset_kind) @keyword
(reset_polarity) @keyword

; Operators and punctuation

[
  "="
  "=="
  "!="
  "<="
  ">="
  "&&"
  "||"
  "!"
  "&"
  "|"
  "^"
  "<<"
  ">>"
  "+"
  "-"
  "*"
  "/"
  "%"
  "+%"
  "-%"
  "*%"
  "++"
  ".."
  "..="
  "<>"
  "=>"
  "->"
] @operator

(binary_expression operator: ["<" ">"] @operator)

"@" @punctuation.special

["(" ")" "[" "]" "{" "}"] @punctuation.bracket
(type_arguments ["<" ">"] @punctuation.bracket)
(type_parameters ["<" ">"] @punctuation.bracket)

["," ";" ":" "::" "."] @punctuation.delimiter

; Attribute delimiters win over generic brackets.
(attribute_item ["#" "[" "]"] @attribute)

; `{N + 1}` in generic arguments.
(const_block ["{" "}"] @punctuation.special)
