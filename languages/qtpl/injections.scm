;; Inject Go into code blocks
((go_code
  body: (go_fragment) @injection.content
  (#set! injection.language "go")))

((go_import
  body: (go_fragment) @injection.content
  (#set! injection.language "go")))

((func_statement
  signature: (go_fragment) @injection.content
  (#set! injection.language "go")))
