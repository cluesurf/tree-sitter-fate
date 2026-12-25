; Fate (.fate) scopes, definitions, and references

; ---- Scopes ----

[
  (source_file)
  (form_declaration)
  (mold_declaration)
  (task_declaration)
  (lace_declaration)
  (view_declaration)
  (look_declaration)
  (face_declaration)
  (tone_declaration)
  (flow_declaration)
  (rule_declaration)
  (fact_declaration)
  (test_declaration)
  (hook_declaration)
  (dock_declaration)
  (work_declaration)
  (mask_declaration)
  (suit_declaration)
  (band_declaration)
  (wear_declaration)
  (tree_declaration)
  (mine_declaration)
  (mint_declaration)
  (sandbox_declaration)
  (case_clause)
  (fork_statement)
  (hold_statement)
  (show_statement)
  (miss_statement)
  (walk_statement)
  (sift_statement)
  (risk_statement)
  (tool_statement)
  (block)
] @local.scope

; ---- Definitions ----

(form_declaration
  name: (identifier) @local.definition.type)

(mold_declaration
  name: (identifier) @local.definition.type)

(mask_declaration
  name: (identifier) @local.definition.type)

(band_declaration
  name: (identifier) @local.definition.type)

(face_declaration
  name: (identifier) @local.definition.type)

(look_declaration
  name: (identifier) @local.definition.type)

(tone_declaration
  name: (identifier) @local.definition.type)

(task_declaration
  name: (identifier) @local.definition.function)

(lace_declaration
  name: (identifier) @local.definition.function)

(view_declaration
  name: (identifier) @local.definition.function)

(flow_declaration
  name: (identifier) @local.definition.function)

(work_declaration
  name: (identifier) @local.definition.function)

(tree_declaration
  name: (identifier) @local.definition.macro)

(rule_declaration
  name: (identifier) @local.definition.function)

(fact_declaration
  name: (identifier) @local.definition.function)

(mine_declaration
  name: (identifier) @local.definition.function)

(mint_declaration
  name: (identifier) @local.definition.function)

(take_clause
  name: (identifier) @local.definition.parameter)

(seat_clause
  name: (identifier) @local.definition.parameter)

(save_statement
  target: (identifier) @local.definition.var)

(firm_statement
  name: (identifier) @local.definition.constant)

(flex_statement
  name: (identifier) @local.definition.var)

(host_statement
  name: (identifier) @local.definition.constant)

(link_clause
  name: (identifier) @local.definition.field)

(find_statement
  name: (identifier) @local.definition.import)

; ---- References ----

(identifier) @local.reference
