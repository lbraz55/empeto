# Fixture de compatibilidade da 0.9.1

Gerada em 29/11/2026 com o código da tag `v0.9.1` (schema 7), sem alterações:

1. `cargo run --example seed_demo -- <pasta>/workout.db`
2. um exemplo descartável que chamou `create_backup` (sem senha e com a senha `1234`) e gravou os números de
   `counts`, `list_plans_full`, `list_session_summaries_limit`, `history_exercises`, `exercise_evolution` e
   `month_report` em `reference-0.9.1.json`.

Não edite estes arquivos: eles representam os dados de quem instalou a 0.9.1. Os testes copiam para uma pasta
temporária antes de abrir (abrir migra o banco).
