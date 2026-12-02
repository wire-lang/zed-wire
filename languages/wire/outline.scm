(attribute_item) @annotation

(domain_item
  (visibility)? @context
  "domain" @context
  name: (_) @name) @item

(struct_item
  (visibility)? @context
  "struct" @context
  name: (_) @name) @item

(field_declaration
  name: (_) @name) @item

(enum_item
  (visibility)? @context
  "enum" @context
  name: (_) @name) @item

(enum_variant
  name: (_) @name) @item

(interface_item
  (visibility)? @context
  "interface" @context
  name: (_) @name) @item

(module_item
  (visibility)? @context
  "module" @context
  name: (_) @name) @item

(extern_module_item
  (visibility)? @context
  "extern" @context
  "module" @context
  name: (_) @name) @item

(pipeline_item
  (visibility)? @context
  "pipeline" @context
  name: (_) @name) @item

(function_item
  (visibility)? @context
  "fn" @context
  name: (_) @name) @item

(const_item
  (visibility)? @context
  "const" @context
  name: (_) @name) @item

(type_item
  (visibility)? @context
  "type" @context
  name: (_) @name) @item

(reg_declaration
  "reg" @context
  name: (_) @name) @item

(mem_declaration
  "mem" @context
  name: (_) @name) @item
