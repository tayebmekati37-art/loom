# M3 Supported Subset

Validated end-to-end (via cargo test --test cobol_pipeline):
  - hello/program.cob   DISPLAY '<literal>' + STOP RUN              -> 'HELLO'
  - pic/program.cob     01 PIC + MOVE <n> TO <var> + DISPLAY <var>   -> '100'
  - perform/program.cob PERFORM <paragraph> + paragraph labels    -> 'OK'

Not validated: real COBOL runtime comparison (no interpreter available); numeric PIC maps to f64 (integer display matches by chance of Rust f64 Display); COMP/COMP-3; GO TO; EVALUATE; file I/O; EXEC SQL; CALL with arguments.

Deferred: M7 interpreter var lookup for DISPLAY <var>; M4 RPG/PL-I -> Rust; M5 Python/C++.
