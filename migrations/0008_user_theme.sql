-- Temas salvos pelo usuário (personalização, docs/ANALISE_EVOLUCAO.md seção 3).
-- O tema ativo fica em app_preference ('theme.current'); aqui ficam os temas guardados para trocar,
-- exportar e importar. `json` é um ThemeSpec já validado pelo núcleo (src/theme.rs).
CREATE TABLE user_theme (
    id          INTEGER PRIMARY KEY,
    name        TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 60),
    json        TEXT    NOT NULL CHECK (length(json) <= 65536),
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
