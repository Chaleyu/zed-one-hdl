(comment) @spell @comment

(command name: (simple_word) @function)

"proc" @keyword.function @keyword

(procedure
  name: (_) @variable
)

(set (id) @variable)

(argument
  name: (_) @variable.parameter @variable
)

((simple_word) @variable.builtin @variable
               (#any-of? @variable.builtin
                "argc"
                "argv"
                "argv0"
                "auto_path"
                "env"
                "errorCode"
                "errorInfo"
                "tcl_interactive"
                "tcl_library"
                "tcl_nonwordchars"
                "tcl_patchLevel"
                "tcl_pkgPath"
                "tcl_platform"
                "tcl_precision"
                "tcl_rcFileName"
                "tcl_traceCompile"
                "tcl_traceExec"
                "tcl_wordchars"
                "tcl_version"))


"expr" @function.builtin @function
"regsub" @function.builtin @function

; Highlight switch arguments as string
(command
    name: (simple_word) @keyword
    arguments:
        (word_list
            (braced_word
                (command
                    name: (simple_word) @string)))
    (#eq? @keyword "switch"))

(command
  name: (simple_word) @function.builtin @function
  (#any-of? @function.builtin
   "cd"
   "exec"
   "exit"
   "incr"
   "info"
   "join"
   "puts"
   "regexp"
   "split"
   "subst"
   "trace"
   "source"))

; Highlight unset and variable arguments as variables
(command
    name: (simple_word) @keyword
    arguments: (word_list) @variable
    (#any-of? @keyword
        "unset"
        "variable"))

(command name: (simple_word) @keyword
         (#any-of? @keyword
          "append"
          "break"
          "catch"
          "continue"
          "default"
          "dict"
          "error"
          "eval"
          "global"
          "lappend"
          "lassign"
          "lindex"
          "linsert"
          "list"
          "llength"
          "lmap"
          "lrange"
          "lrepeat"
          "lreplace"
          "lreverse"
          "lsearch"
          "lset"
          "lsort"
          "package"
          "return"
          "trap"
          "throw"))

[
 "catch"
 "error"
 "global"
 "namespace"
 "on"
 "set"
 "try"
 "finally"
 ] @keyword

(unpack) @operator

[
 "while"
 "foreach"
 ; "for"
 ] @repeat @keyword

[
 "if"
 "else"
 "elseif"
 ] @conditional @keyword

[
 "**"
 "/" "*" "%" "+" "-"
 "<<" ">>"
 ">" "<" ">=" "<="
 "==" "!="
 "eq" "ne"
 "in" "ni"
 "&"
 "^"
 "|"
 "&&"
 "||"
 ] @operator

(variable_substitution) @variable
(quoted_word) @string
(braced_word_simple) @string
(set name: (braced_word_simple) @variable)
(escaped_character) @string.escape

[
 "{" "}"
 "[" "]"
 ";"
 ] @punctuation.bracket @punctuation.delimiter

(braced_word "{*}" @string)

(number) @number

((simple_word) @number
               (#match? @number
                   "^[0-9]+$|^[+-]?[0-9]+$"))


((simple_word) @boolean
               (#any-of? @boolean "true" "false"))

; after apply array auto_execok auto_import auto_load auto_mkindex auto_qualify
; auto_reset bgerror binary chan clock close coroutine dde encoding eof fblocked
; fconfigure fcopy file fileevent filename flush format gets glob history http
; interp load mathfunc mathop memory msgcat my next nextto open parray pid
; pkg::create pkg_mkIndex platform platform::shell pwd re_syntax read refchan
; registry rename safe scan seek self socket source string tailcall tcl::prefix
; tcl_endOfWord tcl_findLibrary tcl_startOfNextWord tcl_startOfPreviousWord
; tcl_wordBreakAfter tcl_wordBreakBefore tcltest tell time timerate tm
; transchan unknown unload update uplevel upvar vwait yield yieldto zlib

; XDC-specific command names.
(command
  name: (simple_word) @function.builtin
  (#any-of? @function.builtin
    "create_clock" "create_generated_clock" "set_property" "get_property"
    "get_ports" "get_pins" "get_cells" "get_nets" "get_clocks"
    "get_timing_paths" "get_drc_violations" "create_pblock" "resize_pblock"
    "add_cells_to_pblock" "set_false_path" "set_multicycle_path"
    "set_max_delay" "set_min_delay" "set_input_delay" "set_output_delay"
    "set_clock_uncertainty" "set_clock_groups" "set_clock_latency"
    "set_load" "set_driving_cell" "set_case_analysis" "set_disable_timing"
    "set_external_delay" "set_hierarchy_separator" "set_msg_config"
    "set_param" "set_property" "write_xdc" "read_xdc" "link_design"
    "synth_design" "opt_design" "place_design" "route_design"
    "write_bitstream" "open_project" "close_project" "current_project"))

; Common XDC property names.
((simple_word) @constant.builtin
  (#any-of? @constant.builtin
    "PACKAGE_PIN" "IOSTANDARD" "DRIVE" "SLEW" "IN_TERM" "OUT_TERM"
    "ASYNC_REG" "MARK_DEBUG" "KEEP" "KEEP_HIERARCHY" "DONT_TOUCH"
    "CLOCK_DEDICATED_ROUTE" "CONFIG_MODE" "BITSTREAM.CONFIG.SPI_BUSWIDTH"
    "PROPERTY" "PORT" "DIRECTION" "LOC" "BEL" "REF_NAME" "IS_LOC_FIXED"))