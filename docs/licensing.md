# Licenciamento e Esclarecimento Comercial / Licensing & Commercial Model — Huginn Sentinel

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary>Clique para expandir / recolher o documento de licenciamento em português</summary><br>

# Huginn Sentinel — Licenciamento, Termos de Código Aberto e Esclarecimento Comercial

**Versão:** `2026.12.1.0`  
**Data:** `1 de dezembro de 2026`  
**Licença do Código-Fonte:** GNU Affero General Public License v3.0 (`GNU AGPLv3`)  
**Autor e Detentor dos Direitos Autorais:** Fernando Nillsson Cidade  

---

## 1. Visão Geral do Modelo de Licenciamento

O **Huginn Sentinel** é uma plataforma corporativa e ferramenta técnica distribuída com total transparência sob o modelo de software livre copyleft forte através da **GNU Affero General Public License v3 (AGPLv3)**:

| Componente | Licença | Usos Permitidos |
|---|---|---|
| **Código-Fonte Rust (`src/`, `tests/`, `Cargo.toml`)** | [GNU AGPLv3](../LICENSE) | 100% Livre: Estudo, execução, modificação, auditoria, distribuição comercial e não comercial, com obrigação de compartilhamento do código-fonte modificado sob os mesmos termos (cabeçalhos `SPDX-License-Identifier: AGPL-3.0-only`). |
| **Binários Oficiais da Microsoft Store** | EULA Comercial Próprio (Substitui o SALT — ADA § 4.i) | Uso comercial em dispositivos vinculados à conta Microsoft com validade técnica de 12 meses (Lei nº 9.609/1998 Arts. 7º e 8º), isenção de copyleft para uso interno, salvaguarda imperativa BR/UE e suporte por e-mail. |
| **Documentação (`docs/`, `MANUAL.md`), Textos Institucionais (`src/assets/`), Marcas e Ícones** | Todos os Direitos Reservados (`All Rights Reserved` — Lei nº 9.610/1998, LPI Art. 195 e AGPLv3 § 7(e)) | Reserva prospectiva exclusiva de manuais, textos legais oficiais (`ABOUT`, `CLC`, `COPYRIGHT`, `EULA`, `PRIVACY_POLICY`, `RELEASE`), identidade visual e sinal distintivo "Huginn Sentinel", preservada a irrevogabilidade sobre commits anteriores (AGPLv3 § 2). |
| **Binários Compilados por Terceiros / Forks** | GNU AGPLv3 | Livres para compilar, empacotar e distribuir sob responsabilidade própria com código-fonte sob GNU AGPLv3, utilizando os templates neutros de interface em `about.rs` ou documentação própria sem falsa associação de origem. |
| **550 Crates Rust de Terceiros e Fontes Embarcadas** | MIT / Apache-2.0 / BSD-2/3 / OFL-1.1 / Ubuntu-font-1.0 / Unicode-3.0 / BSL-1.0 / Zlib / bzip2-1.0.6 / ISC / CC0-1.0 / Domínio Público | Zero dependências obrigatórias GPL/AGPL/LGPL em `Cargo.lock`; atribuições e textos integrais mantidos em `src/assets/NOTICES/` e `src/assets/LICENSES/`. |

---

## 2. Direitos de Código Aberto (GNU AGPLv3)

Todo o código-fonte do Huginn Sentinel — abrangendo o motor de monitoramento assíncrono em Rust (`notify` / `ReadDirectoryChangesW`), o subsistema de 58 colunas de metadados enriquecidos e harmonizados, a persistência relacional local SQLite em modo WAL (`DbWriter`), a planilha virtualizada em 4 quadrantes com fixação 2D de linhas e colunas, os menus persistentes por hover, as 17 janelas modeless independentes (incluindo o Sistema de Limpeza de Dados Granular), o motor heurístico de regras canônicas (`SEC-R01` a `SEC-R06`), a central de 17 gráficos estatísticos em GPU, o utilitário autônomo CLI (`huginn-cli`) e o sistema de internacionalização em 6 idiomas — está licenciado sob a **GNU Affero General Public License v3 (AGPLv3)**.

---

## 3. Política de Duplo Licenciamento (Dual-Licensing) e Concessão Comercial

O Huginn Sentinel adota formalmente o modelo de **Duplo Licenciamento** (*Dual-Licensing*):
1. **Modalidade Comunitária (GNU AGPLv3):** Livre e gratuita para qualquer pessoa que deseje utilizar, inspecionar, auditar ou colaborar com o projeto, sujeitando-se às obrigações de reciprocidade e copyleft da AGPLv3;
2. **Modalidade Comercial (Microsoft Store):** Para empresas, organizações e profissionais que desejam usufruir da instalação binária oficial assinada no Windows sem obrigações de divulgação de código-fonte decorrentes de usos internos. A aquisição na Microsoft Store rege-se pelo **EULA Comercial próprio** do Huginn Sentinel (que substitui expressamente o SALT nos termos da **ADA Seção 4.i**), com validade técnica de **12 meses** (Lei nº 9.609/1998 Arts. 7º e 8º), salvaguarda integral das normas imperativas de consumo e produto (CDC no Brasil; BGB § 309 Nr. 7, Code de la consommation, Codice del Consumo, TRLGDCU e Diretivas UE 2019/770 e 2024/2853 Art. 15) e suporte por e-mail no melhor esforço. Contribuições externas ao repositório ficam condicionadas ao **Inbound Dual-License Grant (CLA)** constante em [CONTRIBUTING.md](../CONTRIBUTING.md).

> **Declaração Expressa de Fernando Nillsson Cidade:**  
> Eu, **Fernando Nillsson Cidade**, na qualidade de criador original e único detentor dos direitos autorais do projeto **Huginn Sentinel**, declaro e concedo expressamente a qualquer indivíduo, empresa ou organização todas as permissões consagradas na licença **GNU Affero General Public License v3 (GNU AGPLv3)**, incluindo, sem restrição:
> - O direito de usar, compilar, executar e testar o software para qualquer finalidade corporativa, pessoal, governamental ou acadêmica;
> - O direito de modificar, aprimorar, adicionar novas regras heurísticas, novos gráficos ou novos idiomas;
> - O direito de **distribuir comercialmente** ou fornecer serviços baseados no software, desde que quaisquer versões modificadas e seus respectivos códigos-fonte sejam mantidos públicos e acessíveis sob a mesma licença GNU AGPLv3.

---

## 4. Separação entre Código-Fonte (AGPLv3) e Materiais Institucionais Reservados

De forma **prospectiva** — preservando integralmente a irrevogabilidade dos termos da GNU AGPLv3 sobre contribuições e *commits* já publicados no histórico do repositório conforme a **Seção 2 da AGPLv3** — estabelece-se a separação jurídica entre o código-fonte do software e os ativos institucionais e editoriais do titular:
- **Código-Fonte Rust (`src/`, `tests/`, `src/build.rs`):** Licenciado integralmente sob **GNU AGPLv3** (`SPDX-License-Identifier: AGPL-3.0-only`).
- **Documentação, Textos Institucionais, Marcas e Ícones (`docs/`, `MANUAL.md`, `src/assets/ABOUT`, `CLC`, `COPYRIGHT`, `EULA`, `PRIVACY_POLICY`, `RELEASE` e `src/assets/icons/`):** Permanecem protegidos sob **Todos os Direitos Reservados (All Rights Reserved)** nos termos da **Lei nº 9.610/1998 (Direitos Autorais)**, da **Lei nº 9.279/1996 (Art. 195 — proteção contra concorrência desleal sobre o Sinal Distintivo em Uso "Huginn Sentinel")** e da **Seção 7(e) da GNU AGPLv3**.
- **Regra para Forks e Compilações de Terceiros:** Mantenedores de forks não estão autorizados a reutilizar o nome comercial oficial, os documentos legais da versão comercial na Microsoft Store ou a identidade visual do titular para identificar obras derivadas. Quando os textos institucionais oficiais não estiverem presentes ou forem substituídos em builds comunitárias, `src/ui/dialogs/about.rs` disponibiliza automaticamente templates neutros (`obter_template_neutro_fork`) para que cada fork forneça sua própria identidade e avisos em conformidade com a AGPLv3.

---

## 5. Licenças de Terceiros e Auditoria Integral de `Cargo.lock`

A auditoria exaustiva de todos os **550 crates de terceiros** listados em `Cargo.lock` (incluindo os **308 crates** efetivamente compilados para o alvo `x86_64-pc-windows-msvc`) confirmou **zero dependências obrigatoriamente GPL, AGPL ou LGPL**:
1. **egui / eframe (`0.37.0`):** `MIT OR Apache-2.0`. O crate `epaint_default_fonts` embute estaticamente fontes tipográficas sob **OFL-1.1** (`Hack-Regular.ttf`, `NotoEmoji-Regular.ttf`), **Ubuntu-font-1.0** (`Ubuntu-Light.ttf`) e **MIT** (`emoji-icon-font.ttf`).
2. **rusqlite (`0.41.0` com feature `bundled`):** Crate `rusqlite` sob **MIT** e motor SQLite3 dedicado ao **Domínio Público**.
3. **notify (`8.2.1`):** Dedicado ao Domínio Público sob **CC0-1.0**.
4. **Eleição Permissiva em Crates Disjuntivos:** `self_cell@1.3.0` (`Apache-2.0 OR GPL-2.0-only`) utilizado sob **Apache-2.0**; `r-efi@5.3.0/6.0.0` (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`) utilizado sob **MIT / Apache-2.0**.
5. **Demais Crates do Grafo Compilado:** **Unicode-3.0** (`icu_*`, `zerovec`, `unicode-ident`), **BSD-2-Clause** (`rav1e`, `arrayref`), **BSD-3-Clause** (`tiny-skia`, `zstd`, `exr`), **BSL-1.0** (`clipboard-win`, `error-code`), **Zlib** (`zlib-rs`, `slotmap`, `foldhash`, `bytemuck`), **bzip2-1.0.6** (`libbz2-rs-sys`), **ISC** (`libloading`) e **MIT / Apache-2.0** (`windows-sys`, `chrono`, `serde`, `quick-xml`, `zip`, `rfd`, `crossbeam-channel`, `sha2`, `sha1`, `md-5`, `parking_lot`).

Todos os **14 textos integrais das licenças reais** constam em `src/assets/LICENSES/` e o inventário completo dos 550 crates encontra-se nos arquivos `src/assets/NOTICES/NOTICE_*.txt`.

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary>Click to expand / collapse the licensing document in English</summary><br>

# Huginn Sentinel — Licensing, Open Source Terms & Commercial Clarification

**Version:** `2026.12.1.0`  
**Date:** `December 1, 2026`  
**Source Code License:** GNU Affero General Public License v3.0 (`GNU AGPLv3`)  
**Author & Copyright Holder:** Fernando Nillsson Cidade  

---

## 1. Licensing Model Overview

**Huginn Sentinel** is an enterprise-grade platform distributed with absolute transparency under the strong copyleft open-source terms of the **GNU Affero General Public License v3 (AGPLv3)**:

| Component | License | Permitted Uses |
|---|---|---|
| **Rust Source Code (`src/`, `tests/`, `Cargo.toml`)** | [GNU AGPLv3](../LICENSE) | 100% Free: Study, execution, modification, auditing, commercial and non-commercial distribution, subject to sharing modified source code under the same terms (`SPDX-License-Identifier: AGPL-3.0-only`). |
| **Official Microsoft Store Binaries** | Complete Commercial EULA (Supersedes SALT — ADA § 4.i) | Commercial use on devices linked to the purchaser's Microsoft account with 12-month technical validity (Law No. 9.609/1998 Arts. 7–8), internal copyleft exemption, mandatory BR/EU safeguards, and email support. |
| **Documentation (`docs/`, `MANUAL.md`), Institutional Texts (`src/assets/`), Marks & Icons** | All Rights Reserved (Brazilian Law No. 9.610/1998, LPI Art. 195 & AGPLv3 § 7(e)) | Prospective exclusive copyright and distinctive-sign reservation over manuals, official legal texts (`ABOUT`, `CLC`, `COPYRIGHT`, `EULA`, `PRIVACY_POLICY`, `RELEASE`), visual identity, and the "Huginn Sentinel" name, preserving irrevocability for past commits (AGPLv3 § 2). |
| **Third-Party Compiled Binaries / Forks** | GNU AGPLv3 | Free to compile, package, and distribute under your own responsibility with source code under GNU AGPLv3, using neutral UI fallback templates in `about.rs` or your own documentation without brand misrepresentation. |
| **550 Third-Party Rust Crates & Embedded Fonts** | MIT / Apache-2.0 / BSD-2/3 / OFL-1.1 / Ubuntu-font-1.0 / Unicode-3.0 / BSL-1.0 / Zlib / bzip2-1.0.6 / ISC / CC0-1.0 / Public Domain | Zero mandatory GPL/AGPL/LGPL crates in `Cargo.lock`; complete notices and license texts retained under `src/assets/NOTICES/` and `src/assets/LICENSES/`. |

---

## 2. Open Source Rights (GNU AGPLv3)

The complete codebase of Huginn Sentinel — including the asynchronous Windows kernel monitoring engine (`notify` / `ReadDirectoryChangesW`), the 58-column enriched metadata pipeline, the local SQLite WAL persistence (`DbWriter`), the 4-quadrant virtualized spreadsheet with 2D row/column pinning, persistent hover-open menus, 17 independent Windows 11 modeless dialogs (including the Granular Data Cleanup System), canonical security rules (`SEC-R01`–`SEC-R06`), 17 GPU analytics charts, standalone CLI utility (`huginn-cli`), and 6-language localization — is licensed under the **GNU AGPLv3**.

---

## 3. Dual-Licensing Policy & Commercial Authorization

Huginn Sentinel formally adopts a **Dual-Licensing** framework:
1. **Community Edition (GNU AGPLv3):** Free and fully accessible for developers, auditors, and researchers under strong copyleft and reciprocal open-source terms;
2. **Commercial Edition (Microsoft Store):** For organizations and users seeking seamless installation on Windows devices without source-code disclosure obligations for internal workflows. Purchases via the Microsoft Store are governed by Huginn Sentinel's complete **Commercial EULA** (expressly superseding Microsoft Store SALT under **ADA Section 4.i**), providing a **12-month technical validity period** (Law No. 9.609/1998 Arts. 7–8), mandatory BR/EU consumer & product liability safeguards (CDC, BGB § 309 Nr. 7, Code de la consommation, Codice del Consumo, TRLGDCU, Directives (EU) 2019/770 & 2024/2853 Art. 15), and best-effort email support. External repository contributions require the **Inbound Dual-License Grant (CLA)** in [CONTRIBUTING.md](../CONTRIBUTING.md).

> **Rights Holder Statement by Fernando Nillsson Cidade:**  
> I, **Fernando Nillsson Cidade**, as the sole creator and copyright owner of the **Huginn Sentinel** project, hereby expressly grant to any person or organization all permissions established in the **GNU Affero General Public License v3 (AGPLv3)**, including without limitation:
> - The right to use, run, compile, and deploy the software for any commercial, internal, personal, or educational purpose;
> - The right to modify, extend, enhance, and create derivative works;
> - The right to **commercially distribute** or offer services powered by the software, provided that any modified versions and their complete source code are made publicly accessible under the same GNU AGPLv3 terms.

---

## 4. Separation Between Source Code (AGPLv3) and Reserved Institutional Assets

**Prospectively** — while preserving the irrevocability of GNU AGPLv3 permissions already granted for past commits in the repository history under **AGPLv3 Section 2** — this project establishes a clear legal separation between open-source software code and the author's proprietary editorial/branding assets:
- **Rust Source Code (`src/`, `tests/`, `src/build.rs`):** Licensed under **GNU AGPLv3** (`SPDX-License-Identifier: AGPL-3.0-only`).
- **Documentation, Institutional Texts, Marks & Icons (`docs/`, `MANUAL.md`, `src/assets/ABOUT`, `CLC`, `COPYRIGHT`, `EULA`, `PRIVACY_POLICY`, `RELEASE`, and `src/assets/icons/`):** Protected under **All Rights Reserved** pursuant to **Brazilian Copyright Law No. 9.610/1998**, **Industrial Property Law No. 9.279/1996 (Art. 195 — unfair competition protection for the Distinctive Sign in Use "Huginn Sentinel")**, and **GNU AGPLv3 Section 7(e)**.
- **Rule for Third-Party Forks:** Downstream forks are not authorized to reuse the official commercial branding, Microsoft Store legal agreements, or visual trademarks to identify derivative works. If official institutional texts are omitted or replaced in community builds, `src/ui/dialogs/about.rs` provides neutral fallback templates (`obter_template_neutro_fork`) so forks can supply their own identity and legal notices under AGPLv3.

---

## 5. Third-Party Licenses & Complete `Cargo.lock` Audit

Exhaustive inspection of all **550 third-party crates** in `Cargo.lock` (including all **308 third-party crates** compiled into the `x86_64-pc-windows-msvc` release binaries) confirmed **zero mandatory GPL, AGPL, or LGPL dependencies**:
1. **egui / eframe (`0.37.0`):** `MIT OR Apache-2.0`. `epaint_default_fonts` statically embeds fonts under **OFL-1.1** (`Hack-Regular.ttf`, `NotoEmoji-Regular.ttf`), **Ubuntu-font-1.0** (`Ubuntu-Light.ttf`), and **MIT** (`emoji-icon-font.ttf`).
2. **rusqlite (`0.41.0` with feature `bundled`):** `rusqlite` under **MIT**, bundling SQLite3 dedicated to the **Public Domain**.
3. **notify (`8.2.1`):** Dedicated to the Public Domain under **CC0-1.0**.
4. **Permissive License Election on Disjunctive Crates:** `self_cell@1.3.0` (`Apache-2.0 OR GPL-2.0-only`) elected under **Apache-2.0**; `r-efi@5.3.0/6.0.0` (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`) elected under **MIT / Apache-2.0**.
5. **Remaining Compiled Crates:** **Unicode-3.0** (`icu_*`, `zerovec`, `unicode-ident`), **BSD-2-Clause** (`rav1e`, `arrayref`), **BSD-3-Clause** (`tiny-skia`, `zstd`, `exr`), **BSL-1.0** (`clipboard-win`, `error-code`), **Zlib** (`zlib-rs`, `slotmap`, `foldhash`, `bytemuck`), **bzip2-1.0.6** (`libbz2-rs-sys`), **ISC** (`libloading`), and **MIT / Apache-2.0** (`windows-sys`, `chrono`, `serde`, `quick-xml`, `zip`, `rfd`, `crossbeam-channel`, `sha2`, `sha1`, `md-5`, `parking_lot`).

All **14 actual license texts** are shipped under `src/assets/LICENSES/` and the full 550-crate inventory is maintained in `src/assets/NOTICES/NOTICE_*.txt`.

</details>
