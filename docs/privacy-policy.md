# Política de Privacidade / Privacy Policy — Huginn Sentinel

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary>Clique para expandir / recolher a Política de Privacidade em português</summary><br>

# Política de Privacidade do Huginn Sentinel

**Versão:** `2026.12.1.0`  
**Data:** `1 de dezembro de 2026`  
**Titular / Desenvolvedor:** Fernando Nillsson Cidade  
**Contato Oficial:** `linceu_lighthouse@outlook.com`  

---

## 1. Princípio Fundamental: Privacidade Local (*Local-First*)

O **Huginn Sentinel** opera sob arquitetura **100% Local-First**: todas as operações de monitoramento, extração de metadados, cálculo de hashes SHA-256/SHA-1/MD5, geração de gráficos em GPU e isolamento em quarentena acontecem exclusivamente no dispositivo local do usuário. O aplicativo não efetua conexões de rede externas nem transmite arquivos ou históricos para servidores do desenvolvedor ou terceiros.

## 2. Informações Processadas Localmente

Para desempenhar suas funções no computador do usuário, o aplicativo processa e armazena localmente em `%LOCALAPPDATA%\HuginnSentinel\`:
- **Dados de Monitoramento e Auditoria (`events/huginn_events.db`):** Nomes de arquivos, caminhos completos, carimbos de data/hora, tamanhos, atributos Win32, assinatura Authenticode, entropia e hashes criptográficos referentes apenas aos diretórios selecionados pelo usuário.
- **Segurança, Baseline e Quarentena (`security/huginn_security.db` e `quarantine/`):** Registros de integridade SHA-256, alertas (`SEC-R01` a `SEC-R06`) e arquivos movidos manualmente com dupla confirmação sob extensão `.quar`.
- **Preferências e Registro de Aceite Legal (`legal_acceptance.json`):** Configurações de colunas, idioma, fixação de planilha e registro local do aceite dos termos na primeira execução.
- **Logs Técnicos Locais:** Registros locais em disco para depuração voluntária exclusiva do usuário.

## 3. Controladoria Exclusiva do Cliente (LGPD Art. 5º, VI / GDPR Art. 4(7))

O usuário ou organização que instala e opera o Huginn Sentinel em seus próprios equipamentos ou servidores é o **único Controlador de Dados** nos termos da **LGPD (Lei nº 13.709/2018, Art. 5º, VI)** e do **GDPR (Regulamento UE 2016/679, Art. 4(7))** relativamente a quaisquer dados pessoais de empregados, clientes ou terceiros eventualmente presentes em nomes de arquivos, caminhos ou metadados nos diretórios auditados localmente. O desenvolvedor não possui acesso, posse ou visibilidade sobre esses dados locais e não realiza transferência internacional de dados.

## 4. Distribuição via Microsoft Store e Relatórios de Erro (ADA Seção 9.b / Store Policy 10.5.1)

O código-fonte e o executável do Huginn Sentinel não implementam telemetria própria, SDKs de análise ou publicidade nem envio automático de arquivos.

Quando o aplicativo é adquirido, instalado ou executado através da **Microsoft Store**, a Microsoft Corporation pode coletar dados técnicos de instalação, licenciamento, métricas de uso da loja e relatórios de falhas/erros do Windows (*App Analytics / Error Reporting Data*), conforme as configurações de privacidade do Windows do usuário e a [Política de Privacidade da Microsoft](https://privacy.microsoft.com). O desenvolvedor tem acesso no Microsoft Partner Center exclusivamente a estatísticas agregadas/anonimizadas e registros de falhas (crash reports do Windows Error Reporting) com a única finalidade de diagnosticar defeitos e garantir a estabilidade do software (ADA Seção 9.b).

## 5. Controle Total e Direitos do Titular (LGPD Art. 18 / GDPR Arts. 15–17)

O usuário detém controle integral sobre todos os dados locais, podendo iniciar/parar o monitoramento a qualquer momento, exportar registros sob seu comando ou purgar seletivamente a tabela, o banco de eventos ou o banco de segurança diretamente pelo **Sistema de Limpeza de Dados** na interface, bem como excluir a pasta `%LOCALAPPDATA%\HuginnSentinel\` após a desinstalação.

Solicitações de atendimento enviadas voluntariamente para `linceu_lighthouse@outlook.com` são utilizadas unicamente para responder ao chamado do usuário e podem ser excluídas a pedido a qualquer tempo.

## 6. Público-Alvo e Crianças

O Huginn Sentinel é uma ferramenta técnica destinada a adultos e profissionais de TI, não sendo direcionada a crianças menores de 13 anos (ou idade mínima aplicável nos termos do GDPR Art. 8º e LGPD Art. 14).

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary>Click to expand / collapse the Privacy Policy in English</summary><br>

# Huginn Sentinel Privacy Policy

**Version:** `2026.12.1.0`  
**Date:** `December 1, 2026`  
**Owner / Developer:** Fernando Nillsson Cidade  
**Official Contact:** `linceu_lighthouse@outlook.com`  

---

## 1. Core Principle: Sovereign Local Privacy (*Local-First*)

**Huginn Sentinel** operates under a **100% Local-First** architecture: all filesystem monitoring, metadata extraction, SHA-256/SHA-1/MD5 hashing, GPU chart rendering, and quarantine isolation happen strictly on the user's local machine. The application makes zero outbound network requests and transmits no audited data to the developer or third-party servers.

## 2. Information Processed Locally

To operate on your computer, the application processes and persists locally under `%LOCALAPPDATA%\HuginnSentinel\`:
- **Monitoring & Audit Data (`events/huginn_events.db`):** File names, full paths, timestamps, sizes, Win32 attributes, Authenticode verification state, Shannon entropy, and cryptographic hashes solely for user-selected directories.
- **Security, Baseline & Quarantine (`security/huginn_security.db` & `quarantine/`):** SHA-256 integrity snapshots, rule alerts (`SEC-R01`–`SEC-R06`), and files manually isolated under `.quar` extension following two-step confirmation.
- **Preferences & Legal Consent (`legal_acceptance.json`):** Column configuration, active language, grid pinning, and local record of initial terms acceptance.
- **Local Diagnostic Logs:** Disk-only logs kept exclusively for optional user troubleshooting.

## 3. Customer as Sole Data Controller (GDPR Art. 4(7) / LGPD Art. 5, VI)

The user or organization deploying Huginn Sentinel on its endpoints or servers is the **sole Data Controller** under **GDPR Article 4(7)** and **Brazilian LGPD Article 5, VI** with respect to any employee or third-party personal data contained in file names, directory paths, or metadata within locally audited folders. The developer has zero access to or custody over local databases and performs no cross-border data transfers.

## 4. Microsoft Store Distribution & Platform Error Reporting (ADA Section 9.b / Store Policy 10.5.1)

Huginn Sentinel's codebase and binaries implement zero custom telemetry, zero third-party analytics/ad SDKs, and zero automatic file uploads.

When acquired, installed, or run through the **Microsoft Store**, Microsoft Corporation may collect installation, licensing, store analytics, and OS crash diagnostics (*App Analytics / Error Reporting Data*) pursuant to your Windows privacy settings and the [Microsoft Privacy Statement](https://privacy.microsoft.com). The developer accesses only aggregated/anonymized metrics and Windows Error Reporting crash summaries inside Microsoft Partner Center solely to diagnose crashes and improve software stability (ADA Section 9.b).

## 5. User Control & Data Subject Rights (GDPR Arts. 15–17 / LGPD Art. 18)

You retain full control over all local data: you can start/stop monitoring at any time, trigger exports on demand, selectively wipe the UI table, events DB, or security DB via the built-in **Data Cleanup System**, and delete `%LOCALAPPDATA%\HuginnSentinel\` upon uninstallation.

Support messages voluntarily sent to `linceu_lighthouse@outlook.com` are used solely to respond to your inquiry and can be deleted upon request at any time.

## 6. Children's Privacy

Huginn Sentinel is a technical utility intended for adult users and IT professionals and is not directed to children under 13 (or applicable statutory age under GDPR Art. 8 / LGPD Art. 14).

</details>
