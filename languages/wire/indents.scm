(_ "{" "}" @end) @indent
(_ "(" ")" @end) @indent
(_ "[" "]" @end) @indent
(type_parameters ">" @end) @indent
(type_arguments ">" @end) @indent

; Continuation lines of a multi-line statement.
[
  (assignment_statement)
  (let_declaration)
  (reg_declaration)
  (const_item)
] @indent
