# Modelo de Segurança / Security Model & Threat Analysis — Huginn Sentinel

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary>Clique para expandir / recolher o modelo de segurança em português</summary><br>

# Huginn Sentinel — Modelo de Segurança e Análise de Ameaças

**Versão:** `2026.12.1.0`  
**Data:** `1 de dezembro de 2026`  
**Nível de Segurança:** Local-First | Sem Sockets Próprios | Triagem Determinística de Integridade (Sem IA Externa)  
**Contexto Operacional:** Windows 10 / 11 / Windows Server 2022+  

---

## 1. Modelo de Ameaças e Garantias de Design

O **Huginn Sentinel** foi concebido para atender políticas rigorosas de governança de TI e auditoria local de arquivos, operando sem transmissão própria de dados para a rede externa e não substituindo soluções antivírus/EDR de kernel.

### 1.1. Garantias Centrais de Segurança
1. **Privacidade Local-First e Zero Sockets Próprios:**
   - A aplicação em si não efetua conexões de rede de entrada ou saída (*inbound* ou *outbound*) e não possui APIs ou contas na nuvem.
   - Em pacotes instalados via Microsoft Store, eventuais dados agregados de erro ou uso coletados pela plataforma Microsoft seguem exclusivamente as preferências de privacidade Windows/Store do usuário (veja [docs/privacy-policy.md](privacy-policy.md)).
   - Todo o processamento, persistência SQLite e geração de gráficos ocorrem localmente em `%LOCALAPPDATA%\HuginnSentinel`.
2. **Determinismo sem IA Externa ou Modelos de Linguagem:**
   - O sistema não utiliza LLMs (Large Language Models), RAG (Retrieval-Augmented Generation) ou APIs de IA na nuvem.
   - Todas as decisões de classificação de eventos, cálculo de risco (0–100) e alertas derivam de lógica algorítmica e matemática determinística, eliminando riscos de injeção de prompt, vazamento de contexto ou alucinações.
3. **Quarentena Controlada com Travas de Segurança e Restauração Validada:**
   - Antes de isolar qualquer item na GUI, um diálogo modal exige **confirmação dupla obrigatória em 2 etapas**, apresentando avisos de impacto operacional.
   - O motor (`src/security/quarantine.rs`) bloqueia automaticamente caminhos e arquivos críticos do Windows (`Windows`, `System32`, `Program Files`, arquivos de paginação, etc.), os binários e arquivos internos da aplicação em `%LOCALAPPDATA%\HuginnSentinel`, e arquivos bloqueados em uso exclusivo ou bancos SQLite ativos (`-wal`, `-shm`, `-journal`, `-lock`).
   - Os arquivos permitidos são movidos para `%LOCALAPPDATA%\HuginnSentinel\quarantine` com extensão inerte `.quar`, verificação SHA-256 pós-cópia (com reversão automática caso o SQLite falhe) e registro técnico na tabela `quarentena` em `%LOCALAPPDATA%\HuginnSentinel\security\huginn_security.db` (registro técnico auxiliar local, sem substituir cadeia de custódia forense legal do CPP arts. 158-A a 158-F).
   - Qualquer rotina de restauração exige conferência estrita do hash SHA-256 contra o registro salvo antes de devolver o arquivo ao disco.
4. **Inspeção Segura do Sistema de Arquivos:**
   - A observação de eventos utiliza notificações assíncronas nativas do Windows (`ReadDirectoryChangesW` via `notify`) desacopladas com canais `crossbeam-channel`.
   - Handles de arquivos para leitura de metadados são abertos exclusivamente em modo somente leitura (`GENERIC_READ`, `FILE_SHARE_READ | FILE_SHARE_WRITE`), sem locks exclusivos que interfiram no funcionamento do sistema operacional.

---

## 2. Fluxo de Captura, Correlação e Detecção de Ameaças

```text
           [Evento do Sistema de Arquivos no Windows]
                               │
                               ▼
        [API Assíncrona ReadDirectoryChangesW (Buffer Ring)]
                               │
                               ▼
          [Fila Thread-Safe de Normalização e Correlação]
                               │
                               ▼
            [Desambiguação Semântica: Move vs. Rename]
            (Elimina pares falsos de criação e exclusão)
                               │
                               ▼
     [Enriquecimento e Harmonização de 58 Colunas de Metadados]
       - Tipo MIME e Magic Numbers reais no cabeçalho
       - Timestamps UTC e locais (criação, modificação, acesso)
       - Hashes criptográficos SHA-256, SHA-1, MD5
       - Verificação de assinatura digital Authenticode
                               │
                               ▼
            [Motor Heurístico de Regras e Risco (0-100)]
                               │
            ┌──────────────────┴──────────────────┐
            ▼                                     ▼
     (Dentro do Padrão)                    (Risco Identificado)
            │                                     │
     [Log Histórico SQLite]               [Alerta em Tempo Real]
                                          [Isolamento / Quarentena]
```

---

## 3. Matriz de Detecção Heurística de Riscos

O Huginn Sentinel avalia cada arquivo e evento através de 6 regras canônicas determinísticas (`src/security/rules.rs`):

| Código | Nome da Regra | Condição de Acionamento | Severidade | Ação Recomendada |
|---|---|---|:---:|---|
| **`SEC-R01`** | Heurística de Ransomware | Rajadas de escrita/modificação com salto de entropia de Shannon e extensões conhecidas de ransomware (`.locked`, `.crypto`). | **Crítico** | Isolamento imediato em quarentena e contenção do processo. |
| **`SEC-R02`** | Extensão Dupla Dissimulada | Arquivo mascarado com múltiplas extensões terminando em executável ou script (ex: `fatura.pdf.exe`). | **Alto** | Quarentena preventiva e inspeção técnica. |
| **`SEC-R03`** | Executável Não Assinado em Temp/AppData | Binário PE sem assinatura digital Authenticode válida detectado em pastas temporárias do usuário. | **Alto** | Validação de proveniência e bloqueio de execução. |
| **`SEC-R04`** | Script de Automação de Alto Risco | Criação ou modificação de scripts (`.ps1`, `.bat`, `.cmd`, `.vbs`, `.js`) em diretórios críticos. | **Médio** | Auditoria de conteúdo e verificação de autorização. |
| **`SEC-R05`** | Executável Oculto no Sistema | Arquivo executável criado com atributo de arquivo Oculto (`Hidden`) ou de Sistema (`System`). | **Médio** | Inspeção forense de persistência. |
| **`SEC-R06`** | Deriva de Linha de Base (Baseline Drift) | Divergência de hash SHA-256 em relação ao snapshot criptográfico armazenado na base de integridade. | **Alto** | Avaliação de adulteração não autorizada. |

---

## 4. Inteligência PE e Verificação Authenticode

Para arquivos executáveis do Windows (`.exe`, `.dll`, `.sys`), o subsistema `src/security/executable_intel.rs` inspeciona:
- Cabeçalhos PE: Machine Type (x86, x64, ARM64), Subsystem (GUI vs. Console), características e seções.
- Assinatura Authenticode: Consulta via Win32 `WinTrust` (`WinVerifyTrust`) para atestar se o binário foi assinado digitalmente por autoridade certificadora válida ou se está adulterado.
- Entropia de Shannon: Medição matemática de aleatoriedade dos bytes (0.00 a 8.00 bits/byte), permitindo distinguir arquivos comuns de códigos ofuscados, compactados ou empacotados (*packers*).

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary>Click to expand / collapse the security model in English</summary><br>

# Huginn Sentinel — Security Model & Threat Analysis

**Version:** `2026.12.1.0`  
**Date:** `December 1, 2026`  
**Security Level:** Local-First | Zero App Network Sockets | Deterministic Integrity Triage (Zero External AI)  
**Operating Environment:** Windows 10 / 11 / Windows Server 2022+  

---

## 1. Threat Model & Architectural Guarantees

**Huginn Sentinel** is engineered to support IT governance and local file integrity auditing without opening application network connections; it operates as an auxiliary auditing tool and does not replace kernel-level antivirus/EDR software.

### 1.1. Core Security Commitments
1. **Local-First Privacy & Zero Outbound App Sockets:**
   - The application opens zero inbound or outbound network connections and uses no external cloud APIs or accounts.
   - For builds distributed via Microsoft Store, optional Microsoft Store App Analytics / Error Reporting Data remain governed strictly by user Windows/Store privacy preferences (see [docs/privacy-policy.md](privacy-policy.md)).
   - All local processing, SQLite persistence, and graphics rendering take place locally at `%LOCALAPPDATA%\HuginnSentinel`.
2. **Deterministic Governance Without External AI/LLMs:**
   - No large language models (LLMs), RAG pipelines, or cloud AI APIs.
   - All event classifications, quantitative risk scores (0–100), and alerts stem from pure algorithmic and deterministic logic, eliminating prompt injection risks, context leakage, and hallucinations.
3. **Controlled Quarantine with Safety Locks & Verified Restoration:**
   - In the GUI, quarantining any asset requires a mandatory **2-step double confirmation modal** with clear operational risk warnings.
   - The quarantine engine (`src/security/quarantine.rs`) enforces hard safety locks blocking critical Windows OS folders and system files (`Windows`, `System32`, `Program Files`, paging files, etc.), application binaries/internal files inside `%LOCALAPPDATA%\HuginnSentinel`, and active SQLite databases or exclusively locked in-use files.
   - Permitted files are isolated inside `%LOCALAPPDATA%\HuginnSentinel\quarantine` with an inert `.quar` extension, post-copy SHA-256 verification (with automatic rollback on database insert failure), and local technical tracking in the SQLite WAL `quarentena` table at `%LOCALAPPDATA%\HuginnSentinel\security\huginn_security.db` (an auxiliary technical audit record, not statutory legal chain of custody).
   - Restoration strictly validates SHA-256 against the stored record before writing back to disk.
4. **Safe File System Inspection:**
   - Monitored asynchronously via Windows `ReadDirectoryChangesW` (`notify`) decoupled with `crossbeam-channel`.
   - File metadata handles are opened strictly in read-only shared mode (`GENERIC_READ`, `FILE_SHARE_READ | FILE_SHARE_WRITE`), avoiding disruptive exclusive locks.

---

## 2. Threat Capture & Correlation Pipeline

```text
            [Windows File System Kernel Event]
                            │
                            ▼
      [Asynchronous ReadDirectoryChangesW (Ring Buffer)]
                            │
                            ▼
         [Thread-Safe Normalization & Correlation]
                            │
                            ▼
          [Semantic Disambiguation: Move vs. Rename]
                            │
                            ▼
     [58-Column Metadata Enrichment & Harmonization]
       - Magic number header inspection for real MIME
       - High-precision UTC/local timestamps
       - Cryptographic hashes: SHA-256, SHA-1, MD5
       - Authenticode signature validation via WinTrust
                            │
                            ▼
          [Heuristic Security Engine (Risk Score 0-100)]
                            │
            ┌───────────────┴───────────────┐
            ▼                               ▼
      (Within Norm)                  (Threat Flagged)
            │                               │
     [SQLite WAL Log]             [Real-Time Alert]
                                  [Quarantine Sandbox]
```

---

## 3. Canonical Heuristic Rule Matrix

Huginn Sentinel evaluates each event against 6 deterministic canonical rules (`src/security/rules.rs`):

| Code | Rule Name | Trigger Condition | Severity | Recommended Action |
|---|---|---|:---:|---|
| **`SEC-R01`** | Ransomware Heuristics | High-frequency write bursts coupled with Shannon entropy spikes and known ransomware extensions (`.locked`, `.crypto`). | **Critical** | Immediate quarantine isolation and process containment. |
| **`SEC-R02`** | Disguised Double Extension | Masked executable extensions hiding malicious payloads (e.g., `invoice.pdf.exe`). | **High** | Preemptive quarantine and binary inspection. |
| **`SEC-R03`** | Unsigned Binary in Temp/AppData | PE executable lacking valid Authenticode signature found in user temporary directories. | **High** | Provenance verification and execution prevention. |
| **`SEC-R04`** | High-Risk Automation Script | Creation or modification of scripting assets (`.ps1`, `.bat`, `.cmd`, `.vbs`, `.js`) in protected paths. | **Medium** | Content review and change authorization audit. |
| **`SEC-R05`** | Hidden System Executable | Executable file created with Hidden or System attributes active. | **Medium** | Forensic persistence inspection. |
| **`SEC-R06`** | Baseline Compliance Drift | SHA-256 checksum discrepancy compared against the stored cryptographic baseline snapshot. | **High** | Investigate unauthorized file tampering. |

---

## 4. PE Structure & Authenticode Intelligence

For Windows binaries (`.exe`, `.dll`, `.sys`), `src/security/executable_intel.rs` inspects:
- PE Headers: Architecture (x86, x64, ARM64), Subsystem, compile timestamps, and sections.
- Authenticode Signatures: Validated via Win32 `WinTrust` (`WinVerifyTrust`) to verify certificate trustworthiness and detect tampering.
- Shannon Entropy: Mathematical randomness calculation (0.00 to 8.00 bits/byte), separating plain code from encrypted or packed payloads.

</details>
