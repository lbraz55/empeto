# Rastreabilidade: requisitos → implementação → testes

## Requisitos funcionais

| ID | Implementação | Teste |
|---|---|---|
| RF-01 criar/editar/duplicar/excluir ficha | `training/mod.rs` (`create_plan`, `update_plan`, `duplicate_plan`, `delete_plan`); tela Treinos/Editor | `ct01_*`, `duplicate_plan_copies_everything`, `ct12_*` |
| RF-02 dias da semana e/ou sequência | `plan_schedule.weekdays` + `sequence_order`; `next_sequence_day` | `sequence_plans_rotate`, `calendar_planned_by_weekday` |
| RF-03 nome, músculo, tipo, equipamento, séries, reps, carga-alvo | `exercise`, `plan_exercise`; diálogos de exercício | `ct01_*`, `exercise_library_crud` |
| RF-04 iniciar sessão da ficha | `start_session` | `ct03_*` |
| RF-05 registrar carga/reps por série | `record_set` | `ct03_*` |
| RF-06 observações e concluídos | `set_session_notes`, `set_session_exercise_notes`, `finish_session` | `finish_keeps_only_performed_sets_*` |
| RF-07 snapshot | `PlanSnapshot::build`, `plan_snapshot_json` | `ct02_*` |
| RF-08 substituição temporária/permanente | `substitute_exercise`, `undo_substitution` | `ct04_*`, `ct05_*` |
| RF-09 alternativas pesquisáveis sem equivalência | `list_exercises` (filtros), `suggested_alternatives`; aviso no diálogo | `alternatives_are_suggestions`, `search_ignores_accents` |
| RF-10 cronômetro em tela própria | `TimerScreen`, atalho no cabeçalho e na sessão | manual |
| RF-11 duração, pausar, retomar, reiniciar, ajustar | `TimerState` | `pause_does_not_advance`, `adjust_and_reset` |
| RF-12 alertas sonoros/vibração/pré-alerta | `Controller::timer_tick`, `TimerAlarmReceiver`, preferências | `pre_alert_fires_once` + manual |
| RF-13 calendário mês/semana | `calendar/`, `CalendarScreen` | `grid_has_42_days_*`, `calendar_planned_by_weekday` |
| RF-14 histórico e detalhes | `list_session_summaries`, `SessionDetailScreen` | `ct12_*` |
| RF-15 evolução por exercício | `exercise_evolution`, `EvolutionScreen` | `rf15_evolution_by_exercise` |
| RF-16 importação com prévia/mapeamento | `xlsx_import.rs`, `ImportScreen` | `ct08_*`, `preview_*`, `missing_exercise_column_is_error` |
| RF-17 exportação documentada | `xlsx_export.rs`, `ics.rs`, `FORMATO_ARQUIVOS.md` | `rf17_export_and_round_trip_import` |
| RF-18 backup/restauração | `backup.rs` | `ct10_*`, `restore_rejects_tampered_*` |
| RF-19 Home com cartões clicáveis | `Controller::refresh_home`, `HomeScreen` | manual |
| RF-20 preferências | `application/prefs.rs`, `SettingsScreen` | `prefs::tests::round_trip` |

## Documento EMPETO (Fases 1–6)

| Item | Implementação | Teste |
|---|---|---|
| 4.x Identidade, temas, tipografia, densidade | `ui/themes/*`, `assets/branding`, `Controller::apply_appearance` | `prefs::tests::*` + visual |
| 5.x Modo foco, teclado, desfazer, háptico | `ui/screens/focus.slint`, `domain/input.rs`, `application/undo.rs` | `input::tests`, `undo::tests` |
| Biblioteca, favoritos, filtros, modelos | migração 0004, `training/mod.rs`, `training/templates.rs` | `templates::tests`, integração |
| 5.1 Recordes pessoais | `history/records.rs` | `records::tests` |
| 5.4 Sugestão de progressão | `training/progression.rs` | `progression::tests` |
| 8.2 Busca global | `application/search.rs` | `search::tests` |
| 7.1 Gestos (`GestureEvent`) | `application/gestures.rs`, `SwipeGestureHandler` em foco/calendário | `gestures::tests` |
| 7.4 Atalhos personalizáveis | `application/shortcuts.rs`, Configurações › Atalhos da Home | `shortcuts::tests` |
| 7.5 Módulos opcionais | `Prefs::module_*`, Configurações › Recursos opcionais | `prefs::tests::round_trip` |
| 9.1 Painel de armazenamento | `storage::storage_report`, `clear_temp` | `storage::tests` |
| 9.2 Gerenciamento de backups | `storage::list/create/delete_local_backup`, Configurações › Backups | `storage::tests` |
| 9.3 Backup automático semanal | `storage::run_auto_backup`, `prune_automatic` | `auto_backup_weekly_keeps_four_and_spares_manual`, `due_rules_and_empty_db` |
| 8.12 (v1.1) Recuperação de sessão interrompida | `Controller::offer_session_recovery`, `synchronous=FULL` | `interrupted_session_is_recovered_after_reopen` + manual |
| 3.1 (v1.1) Tela de abertura | `res/drawable/splash_background.xml`, `values-v31/styles.xml`, sobreposição em `app.slint` | manual |
| 3.2 (v1.1) Boas-vindas | `ui/screens/onboarding.slint`, `Controller::maybe_onboarding` | `prefs::tests::round_trip` + visual |
| 4.1 (v1.1) Idiomas pt/en/es | `src/i18n`, `resources/i18n`, `scripts/i18n.py` | `tests/i18n.rs`, `i18n::tests`, CI `i18n.py check` |
| 4.2 (v1.1) Tamanho da fonte | `Prefs::text_size` (`ui.font_size`), `Theme.k` × `font-scale` | `legacy_large_text_maps_to_grande` |
| 5.1 (v1.1) Ilustrações | `assets/exercises`, `exercise_media`, `ExerciseArt`, migração 0005 | `exercise_media::tests`, `exercise_media_is_persisted_and_seeded` |
| 5.2 (v1.1) Vídeos (link externo) | `Exercise::video_url`, `validate_video_url`, `Platform::open_url` | `video_links` + manual |
| 9.3 (v1.1) Detalhes do exercício | `ui/screens/exercise_detail.slint`, `Controller::refresh_exercise_detail` | visual |
| 8.1 (v1.1) Tipos de série | `SetKind`, migração 0006, chips no editor, rótulo na sessão | `set_kinds_persist_and_copy_to_session` |
| 8.2 (v1.1) Superséries/circuitos | `training::groups`, `Controller::group_after_set` | `link_unlink_and_normalize`, `superset_navigation` |
| 8.3 (v1.1) Valores da sessão anterior | `refresh_session` (cartão + `repeat_prev`) | visual |
| 8.5 (v1.1) Calculadora de anilhas | `calculators::plates_for`, `ui/screens/tools.slint` | `plates_exact_and_minimal`, `plates_impossible_and_limits` |
| 8.6 (v1.1) Calculadora de aquecimento | `calculators::warmup_sets` | `warmup` |
| 8.4 (v1.1) RPE/RIR | `set_set_effort`, `Prefs::effort`, chips na série | `effort_validation_and_immutability` |
| 8.7 (v1.1) Comparação de sessões | `session_stats`, `ui/screens/compare.slint` | `stats_compare_report_diary` |
| 8.8 (v1.1) Relatórios mensais | `month_report`, Histórico › Mensal | `stats_compare_report_diary` |
| 8.9 (v1.1) Diário | `workout_session.feeling`, `diary`, Histórico › Diário | `stats_compare_report_diary` |
| 12 (v1.1) Desempenho | índices (0007), paginação do histórico, busca otimizada | `tests/bench.rs` (manual) |
| 6.1 (v1.1) WellHub | atalho `wellhub` → `Platform::open_app_or_url("com.gympass", WELLHUB_URL)` + `<queries>` | manual (aparelho) |
| 7.1 (v1.1) Verificação de atualizações | `src/updater`, `scripts/update-metadata.py`, Sobre › Atualizações | `updater::tests` |
| 7.2 (v1.1) Instalação e segurança | `MainActivity.updateDownload/verifyApk/installApk`, `UpdateInstallReceiver` | `parse_evaluate_and_safety` + manual |
| 13 (v1.1) Permissões | manifesto (INTERNET, REQUEST_INSTALL_PACKAGES, sem cleartext) | `android_manifest_is_minimal` |
| 10.1 (v1.1) FAQ no app | `application::faq`, Configurações › Ajuda e suporte | visual |
| 10.2 (v1.1) Contato por e-mail | `Platform::compose_email` → `MainActivity.composeEmail` (ACTION_SENDTO) | manual (aparelho) |
| 11 (v1.1) Repositório | README, docs/INSTALACAO, DESENVOLVIMENTO, FAQ, LICENCAS, images, diagrama | — |
| 9.4 Widget Android | `application/widget.rs`, `EmpetoWidget.java` | `widget::tests` + manual |

## Regras de negócio

| ID | Garantia |
|---|---|
| RN-01 sessão é registro histórico | Gatilhos SQLite + checagens na aplicação (`completed_session_is_immutable_at_db_level`) |
| RN-02 planejado ≠ realizado | Só sessões `completed` entram no histórico; finalizar exige ≥ 1 série (`rn02_*`) |
| RN-03 substituição temporária × permanente | `substitute_exercise(…, permanent)` (`ct04`, `ct05`) |
| RN-04 original e substituto no histórico | `original_*` e `performed_*` em `session_exercise` |
| RN-05 realizado separado do planejado | `planned_*` × `actual_*` em `session_set` |
| RN-06 fim do descanso não conclui série | `TimerEvent` só afeta o cronômetro; ação opcional configurável (`finish_does_not_imply_anything_else`) |
| RN-07 cronômetro em segundo plano | Instante de término em `CLOCK_BOOTTIME`; alarme + recálculo ao voltar (`background_recompute_*`, `reboot_falls_back_*`) |
| RN-08 excluir ficha não apaga histórico | `ON DELETE SET NULL` + nomes copiados (`ct12_*`) |
| RN-09 importação não sobrescreve sem confirmação | Prévia sem gravação; `ConflictPolicy::CreateNew` padrão (`ct08_*`) |
| RN-10 avisar campos não reconhecidos/incompletos | `unrecognized_columns`, avisos por linha (`ct08_*`) |

## Não funcionais

| ID | Como |
|---|---|
| RNF-01 offline | Sem `INTERNET` no manifesto (`android_manifest_is_minimal`) |
| RNF-02 privacidade | Banco no diretório privado; `allowBackup=false`; sem coleta |
| RNF-03 integridade | Transações, FKs, CHECKs, validação antes de gravar |
| RNF-06 acessibilidade | Alvos ≥ 48 px, contraste alto, rótulos acessíveis, marcadores por forma (não só cor), texto grande |
| RNF-07 tempo confiável | Instante de término + relógio monotônico |
| RNF-08 portabilidade | XLSX documentado, backup restaurável |
| RNF-10 manutenibilidade | Módulos separados, testes automatizados, migrações versionadas |

## Checklist em aparelho real (CT-06, CT-11 e seção 4.5)

- [ ] Instalar o APK, abrir, criar ficha e sessão em modo avião (CT-11).
- [ ] Iniciar descanso de 30 s, bloquear a tela: alerta/vibração no fim; ao desbloquear, tempo correto (CT-06).
- [ ] Pausar, aguardar, retomar: tempo não avança na pausa (CT-07).
- [ ] Negar notificações: cronômetro segue funcionando na tela, mensagem de limitação aparece.
- [ ] Botão Voltar do Android fecha diálogos e volta telas.
- [ ] Rotacionar a tela durante a sessão.
- [ ] Importar o modelo XLSX baixado pelo próprio app; importar arquivo inválido (CT-08/09).
- [ ] Criar backup, desinstalar, reinstalar, restaurar (CT-10).
