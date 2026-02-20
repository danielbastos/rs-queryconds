# criteria

Biblioteca Rust para montar critérios de busca e gerar cláusulas SQL (`WHERE`, `ORDER BY`, `LIMIT`, `OFFSET`) a partir de uma estrutura tipada.

## Estruturas principais

- `Query`: representa a consulta final.
- `SearchOptions`: opções de paginação e ordenação.
- `FilterValue`: condição individual (campo, operador, valor) com suporte a condições aninhadas em `next`.
- `LogicalOperator`: operador lógico entre condições (`And`, `Or`).
- `Operator`: operadores de comparação (`Eq`, `Neq`, `Gt`, `Like`, etc).

## Exemplo de uso

```rust
use criteria::{FilterValue, Operator, Query, SearchOptions};

let query = Query {
    conds: Box::new(vec![
        FilterValue {
            operator: Operator::Eq,
            field: "status".to_string(),
            value: "active".to_string(),
            ..FilterValue::default()
        },
    ]),
    options: SearchOptions {
        limit: Some(10),
        order_by: Some("name".to_string()),
        ..SearchOptions::default()
    },
    ..Query::default()
};

let sql = query.sql();
```

## Executando testes

```bash
cargo test
```

Para exibir `println!` durante os testes:

```bash
cargo test -- --nocapture
```

## Observações

- A biblioteca tem por finalidade apenas o estudo de rust e não um código de produção.
