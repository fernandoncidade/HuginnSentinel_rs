# Notas de Lançamento / Release Notes — v2026.12.1.0

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary>Clique para expandir / recolher as notas de versão em português</summary><br>

# Huginn Sentinel — Release v2026.12.1.0

**Versão Oficial:** `2026.12.1.0`  
**Tag de Versão:** `v2026.12.1.0`  
**Data de Publicação:** 1 de dezembro de 2026  
**Autor:** Fernando Nillsson Cidade  
**Repositório Oficial:** [GitHub HuginnSentinel_rs](../)  

---

## 1. Artefatos de Instalação e Hashes Criptográficos

Valide a integridade do pacote baixado antes da execução utilizando o cmdlet nativo do PowerShell:

```powershell
Get-FileHash -Path ".\builds\huginnsentinel\release\huginnsentinel.exe" -Algorithm SHA256
Get-FileHash -Path ".\builds\huginnsentinel\release\huginnsentinel-cli.exe" -Algorithm SHA256
```

| Nome do Artefato | Formato | Arquitetura Alvo | Descrição |
|---|---|:---:|---|
| `huginnsentinel.exe` | Executável Nativo Windows (GUI) | x64 (MSVC, CRT estática) | Aplicação desktop em modo imediato acelerada na GPU com interface em egui 0.37, sem dependências externas de runtime. |
| `huginnsentinel-cli.exe` | Utilitário Headless de Console | x64 (MSVC, CRT estática) | Executável autônomo para automações PowerShell, agendamentos e CI/CD, sem dependências externas de runtime. |
| `Source code (zip / tar.gz)` | Arquivos de Código-Fonte | Qualquer | Código-fonte completo em Rust (Edição 2024) sob licença GNU AGPLv3. |

---

## 2. Destaques da Versão 2026.12.1.0

Esta versão consolida a modernização da toolchain e da linguagem para Rust Edition 2024, o endurecimento jurídico-técnico (travas de quarentena, confirmação dupla em 2 etapas, consentimento inicial clickwrap, aviso legal no CLI e auditoria integral de 550 crates de terceiros), e a higienização das distribuições limpas (local e externa):

- **Modernização da Toolchain e Migração para Rust Edition 2024 (`rustc 1.100.0` / `cargo 1.100.0`):**
  - Atualização do manifesto do projeto (`Cargo.toml`) para `edition = "2024"` e `rust-version = "1.100.0"` (ferramentas externas de versionamento residem fora deste repositório, sem chaves ou caminhos locais).
  - Adequações de conformidade com a Edition 2024 no código-fonte, incluindo blocos FFI explicitamente marcados (`unsafe extern "system"`), diretivas modernas do Cargo (`cargo::rerun-if-changed=`) e ergonomia de correspondência de padrões.
- **Distribuição Limpa Ultraenxuta (Local e Externa):**
  - Aprimoramento de `scripts/gerar_distribuicao_limpa.ps1` e `.vscode/tasks.json` com limpeza prévia total dos diretórios de destino e lista estrita de inclusão de recursos de runtime.
  - Consolidação para exatamente 65 arquivos essenciais no pacote principal (2 executáveis autônomos `+crt-static`, `src\assets\icons\huginn.ico`, 48 documentos multilíngues e 14 licenças reais em `LICENSES/`, removendo licenças ociosas de outras linguagens, cópias redundantes de `src/language/*.json` já embutidas no binário e 19 imagens/ícones não utilizados em runtime).
- **Endurecimento Jurídico-Técnico e Proteções Operacionais:**
  - **Consentimento Legal Inicial (Clickwrap):** Novo diálogo de aceite inicial na GUI (`legal_consent.rs` + `legal_acceptance.rs`) com acesso ao EULA, Política de Privacidade ([docs/privacy-policy.md](privacy-policy.md)) e CLC, além de aviso operacional não-bloqueante no `huginnsentinel-cli.exe` preservando `stdout` limpo para JSON/CSV.
  - **Quarentena Controlada:** Travas contra pastas/arquivos críticos do Windows, arquivos internos do app e bancos SQLite/arquivos em uso, checagem SHA-256 pós-cópia com reversão automática e confirmação dupla obrigatória em 2 etapas na GUI.
  - **Conformidade de Licenças e Documentação:** Inventário de 550 crates de terceiros em `NOTICES/` (0 crates GPL/AGPL obrigatórios), cabeçalhos `SPDX-License-Identifier: AGPL-3.0-only`, reserva prospectiva de marca/documentação (AGPLv3 § 7(e)), fallback neutro para forks e CLA de Concessão Dual em `CONTRIBUTING.md`.
- **Reorganização de Imagens da Interface e Artefatos de Empacotamento (`images/interfaces/` e `library/`):**
  - Migração das 36 capturas de tela oficiais nos 6 idiomas para `images/interfaces/<idioma>/`, com atualização completa das referências no `README.md` e documentos associados.
  - Centralização dos scripts Inno Setup (`Huginn*.iss`), manifesto MSIX (`AppxManifest.xml`) e notas de versão (`HuginnSentinel_rs.txt`) no diretório `library/`.
- **Continuidade de Portabilidade, Governança e Privacidade Local-First:**
  - Manutenção dos binários 100% autônomos livres de `VCRUNTIME140.dll` (conformidade Microsoft Store `10.2.4.1`), duplo licenciamento (GNU AGPLv3 e edição comercial com validade técnica de 12 meses / Lei 9.609/1998), suporte unificado (`linceu_lighthouse@outlook.com`), paridade nos 6 idiomas e processamento próprio 100% local (diagnósticos opcionais da plataforma Microsoft Store seguem as configurações do Windows do usuário).

---

## 3. Requisitos de Sistema

- **Sistema Operacional:** Windows 11, Windows 10, Windows Server 2022 / 2019 (64-bit x64).
- **Processador:** Arquitetura x86-64 (Intel Core i3/i5/i7/i9 ou AMD Ryzen).
- **Memória RAM:** Mínimo de 256 MB (consumo típico em operação contínua < 120 MB).
- **Espaço em Disco:** ~80 MB livres para instalação e banco SQLite local.

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary>Click to expand / collapse the release notes in English</summary><br>

# Huginn Sentinel — Release v2026.12.1.0

**Official Version:** `2026.12.1.0`  
**Version Tag:** `v2026.12.1.0`  
**Publication Date:** December 1, 2026  
**Author:** Fernando Nillsson Cidade  
**Official Repository:** [GitHub HuginnSentinel_rs](../)  

---

## 1. Installation Packages & Cryptographic Checksums

Validate package integrity prior to launch using native Windows PowerShell:

```powershell
Get-FileHash -Path ".\builds\huginnsentinel\release\huginnsentinel.exe" -Algorithm SHA256
Get-FileHash -Path ".\builds\huginnsentinel\release\huginnsentinel-cli.exe" -Algorithm SHA256
```

| Package Name | Format | Target Arch | Description |
|---|---|:---:|---|
| `huginnsentinel.exe` | Native Windows GUI Executable | x64 (MSVC, static CRT) | GPU immediate-mode desktop application powered by egui 0.37, with zero external runtime dependencies. |
| `huginnsentinel-cli.exe` | Headless Console Executable | x64 (MSVC, static CRT) | Autonomous CLI utility for PowerShell scripts, task scheduling, and CI/CD pipelines, with zero external runtime dependencies. |
| `Source code (zip / tar.gz)` | Source Code Bundle | Any | Full Rust source code (Edition 2024) licensed under GNU AGPLv3. |

---

## 2. Release Highlights (v2026.12.1.0)

This version consolidates the toolchain and language upgrade to Rust Edition 2024, legal-technical hardening (quarantine safety locks, 2-step UI double confirmation, clickwrap initial consent, CLI operational notice, and full 550-crate third-party dependency audit), and strict clean-distribution optimization (local and external):

- **Toolchain Upgrade & Migration to Rust Edition 2024 (`rustc 1.100.0` / `cargo 1.100.0`):**
  - Updated the workspace manifest (`Cargo.toml`) to `edition = "2024"` and `rust-version = "1.100.0"` (external versioning utilities live outside this repository with no local paths or keys).
  - Applied Edition 2024 compliance adjustments across the codebase, including explicit FFI safety blocks (`unsafe extern "system"`), modern Cargo build directives (`cargo::rerun-if-changed=`), and updated pattern-matching ergonomics.
- **Ultra-Clean Local & External Distribution Pipeline:**
  - Enhanced `scripts/gerar_distribuicao_limpa.ps1` and `.vscode/tasks.json` with full target pre-cleaning and a strict runtime-only allowlist.
  - Consolidated the main distribution package to exactly 65 essential files (2 self-contained `+crt-static` executables, `src\assets\icons\huginn.ico`, 48 multilingual runtime documents, and 14 verified Rust licenses under `LICENSES/`, removing unused third-party licenses, redundant `src/language/*.json` copies already embedded in the binary, and 19 unused runtime icon/image files).
- **Legal-Technical Hardening & Operational Safeguards:**
  - **Initial Clickwrap Legal Consent:** Added `legal_consent.rs` + `legal_acceptance.rs` first-run modal with EULA, Privacy Policy ([docs/privacy-policy.md](privacy-policy.md)), and CLC tabs, plus an operational notice in `huginnsentinel-cli.exe` keeping JSON/CSV `stdout` pure.
  - **Controlled Quarantine:** Added safety locks against critical Windows OS directories/files, internal app binaries/files, and active/locked SQLite databases, post-copy SHA-256 verification with automatic rollback, and mandatory 2-step UI confirmation.
  - **Dependency & License Compliance:** Audited 550 third-party crates in `NOTICES/` (zero mandatory GPL/AGPL crates), added `SPDX-License-Identifier: AGPL-3.0-only` headers, documented prospective branding/docs reservation (AGPLv3 § 7(e)), neutral fork fallback templates, and Dual-License Inbound CLA in `CONTRIBUTING.md`.
- **Reorganization of Interface Screenshots & Packaging Artifacts (`images/interfaces/` and `library/`):**
  - Moved all 36 official screenshots across 6 languages to `images/interfaces/<locale>/`, updating all links across `README.md` and associated documents.
  - Consolidated Inno Setup installer scripts (`Huginn*.iss`), the MSIX manifest (`AppxManifest.xml`), and release tracking notes (`HuginnSentinel_rs.txt`) into `library/`.
- **Continued Portability, Governance & Local-First Privacy:**
  - Preserves 100% self-contained binaries with zero external `VCRUNTIME140.dll` dependencies (Microsoft Store Policy `10.2.4.1`), Dual-Licensing (GNU AGPLv3 and commercial EULA with 12-month technical validity), unified support (`linceu_lighthouse@outlook.com`), 6-language parity, and local application processing (optional Microsoft Store diagnostics follow user Windows preferences).

---

## 3. System Requirements

- **Operating System:** Windows 11, Windows 10, Windows Server 2022 / 2019 (64-bit x64).
- **Processor:** x86-64 architecture (Intel Core i3/i5/i7/i9 or AMD Ryzen).
- **RAM:** Minimum 256 MB (typical consumption < 120 MB).
- **Disk Space:** ~80 MB free disk space for executable and local SQLite database.

</details>

