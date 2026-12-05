<p align="center">
  <img src="assets/picklelink-icon.png" alt="PickleLink 앱 아이콘" width="128">
</p>

<h1 align="center">PickleLink · 피클 PC 커넥터</h1>

<p align="center">
  한국 AI 비서 앱 <b>피클(Pickle)</b>이 Windows · macOS · Linux PC에서 허용한 파일을 검색하고 읽고 쓸 수 있게 해 주는 데스크톱 커넥터입니다. Windows에서는 쓰기 제한 샌드박스와 로컬 승인 창의 보호 아래 프로젝트 명령도 실행할 수 있습니다.
</p>

<p align="center">
  <a href="README.md">한국어</a> · <a href="README.en.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> ·
  <a href="https://github.com/cheapbutsimilar/PickleLink/releases/latest">최신 버전 다운로드</a> ·
  <a href="#빠른-시작">빠른 시작</a> · <a href="#소스에서-빌드">소스 빌드</a> ·
  <a href="CHANGELOG.en.md">업데이트 내역</a>
</p>

> **포크 안내:** PickleLink는 [Aenvo/MuseLink](https://github.com/Aenvo/MuseLink)(MIT License, Copyright (c) 2026 Aenvo)를 포크해 피클 사용자에 맞게 이름과 연결 안내를 바꾼 프로젝트입니다. 터널, 검색, 파일 처리, 샌드박스, 승인 등 핵심 기능은 모두 원본 MuseLink의 것입니다. 자세한 내용은 [라이선스와 크레딧](#라이선스와-크레딧)을 참고하세요.

<p align="center">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0078D4">
  <img alt="Linux x64" src="https://img.shields.io/badge/Linux-x64-FCC624?logo=linux&amp;logoColor=black">
  <img alt="macOS Universal" src="https://img.shields.io/badge/macOS-Universal-181717?logo=apple&amp;logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&amp;logoColor=white">
  <a href="./LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-green"></a>
</p>

![연결 상태, 공개 주소, 파일 활동을 보여 주는 개요 화면](assets/readme/ko/overview.png)

<p align="center">
  <img src="assets/readme/ko/demo.gif" alt="Tailscale Funnel 권한 안내에서 테스트 연결로 전환해 공개 주소를 받고 피클에 연결하는 흐름" width="1000">
</p>

<p align="center"><sub><b>연결 흐름 데모</b> — Tailscale Funnel 권한이 없을 때의 세 단계 안내 → 가입·도메인 없는 테스트 연결로 전환 → 공개 주소 확인까지.</sub></p>

## 화면 미리 보기

오른쪽 아래의 설정 안내가 파일 권한 부여, 공개 연결 준비, 피클 연결, 첫 테스트까지 순서대로 안내합니다. 이후에는 「파일 권한」에서 폴더·디스크 범위와 로컬 명령 실행을 조정하고, 「연결」에서 연결 안내문과 전용 토큰을 복사하고, 「설정 → 데이터」에서 로컬 파일 색인, 로그, 전용 토큰을 관리할 수 있습니다.

<table>
  <tr>
    <td width="33%" align="center">
      <a href="assets/readme/ko/setup-guide.png"><img src="assets/readme/ko/setup-guide.png" alt="연결 화면과 오른쪽 아래의 초기 설정 안내"></a><br>
      <sub>초기 설정 · 피클 연결</sub>
    </td>
    <td width="33%" align="center">
      <a href="assets/readme/ko/file-access.png"><img src="assets/readme/ko/file-access.png" alt="폴더 권한 범위와 명령 실행 샌드박스 스위치가 있는 파일 권한 화면"></a><br>
      <sub>파일 권한 · 권한 범위와 명령 샌드박스</sub>
    </td>
    <td width="33%" align="center">
      <a href="assets/readme/ko/settings.png"><img src="assets/readme/ko/settings.png" alt="일반 설정과 데이터 관리가 있는 설정 화면"></a><br>
      <sub>설정 · 일반 및 데이터</sub>
    </td>
  </tr>
</table>

화면은 PickleLink를 한국어 UI로 직접 띄워 촬영했습니다. 상단에 피클 공식 아이콘과 피클 그린 포인트의 다크 테마, 연결 상태 뱃지·언어 선택·설정 버튼이 보입니다. 폴더 경로, 공개 주소, 접근 통계는 모두 예시 데이터입니다. 영어·일본어·중국어 UI 화면은 각 언어 README에서 볼 수 있습니다.

## 기능 개요

| 기능 | 할 수 있는 일 |
| --- | --- |
| 파일 권한 | 지정한 폴더와 그 하위 폴더, 또는 로컬 고정 디스크 중에서 권한 범위를 고릅니다. 자격 증명과 민감한 시스템 경로는 기본으로 보호됩니다. |
| 로컬 파일 도구 | 피클이 파일 이름으로 검색하고, 폴더를 나열하고, 내용을 읽고, 필요할 때 파일을 쓰거나 폴더를 만들 수 있습니다. 큰 파일은 분할·원본 스트리밍으로 읽습니다. |
| 통제된 명령 실행 | 기본은 꺼짐. 켜면 피클이 권한이 부여된 프로젝트 하위 폴더에서 개발 도구와 통제된 PowerShell/cmd를 실행할 수 있으며, 작업 공간별 고유 SID를 쓰는 Windows 쓰기 제한 샌드박스와 3단계 승인 창의 보호를 받습니다. |
| 공개 연결 | 기본은 Tailscale Funnel(고정 주소 · 추천)이며, 가입·도메인 없이 바로 테스트하는 Cloudflare Quick Tunnel과 자체 도메인의 Cloudflare 네임드 터널도 지원합니다. Quick Tunnel은 앱을 다시 켤 때마다 주소가 바뀝니다. |
| 전용 토큰 | 「연결」에서 피클 연결 안내문과 전용 토큰을 만들고 복사합니다. 「설정 → 데이터」에서 토큰을 교체·폐기하거나 토큰 파일 위치를 열 수 있고, 로그에서는 토큰이 자동으로 가려집니다. |
| 데스크톱 관리 | 시간·결과·범위·키워드로 로그를 검색하고, 「설정 → 데이터」에서 사용량 확인, 로그 삭제/내보내기(JSONL/CSV), 로컬 색인 관리를 합니다. 앱 내 업데이트 확인, 새 버전 알림, 업데이트 내역 창, 로그인 시 자동 실행, 닫을 때 트레이로 최소화를 지원하며 UI 언어는 한국어 / English / 简体中文 / 日本語입니다(기본값 한국어). |

## 다운로드 및 설치

[GitHub Releases](https://github.com/cheapbutsimilar/PickleLink/releases/latest)에서 Windows x64, Linux x64, macOS Universal(Apple Silicon · Intel) 빌드를 고르세요(Windows는 WebView2 필요). 이 포크의 릴리스가 아직 없다면 [소스에서 빌드](#소스에서-빌드)해 사용할 수 있습니다.

| 빌드 | 다운로드 및 실행 |
| --- | --- |
| Windows 포터블 | `PickleLink-<version>-windows-x64-portable.zip`을 내려받아 전체를 압축 해제한 뒤 `muse-connector.exe`를 실행합니다(새 버전 알림과 다운로드 링크 지원). |
| Windows 설치 버전 | `PickleLink-<version>-windows-x64-setup.exe`를 내려받아 설치합니다(「정보 → 업데이트 확인」에서 Minisign 서명 검증을 거친 앱 내 업데이트와 자동 재시작 지원). |
| Linux AppImage | `PickleLink-<version>-linux-x64.AppImage`를 내려받아 실행 권한을 준 뒤 바로 실행합니다(서명 검증을 거친 앱 내 업데이트 지원). |
| Linux deb | `PickleLink-<version>-linux-x64.deb`를 내려받아 패키지 관리자로 설치합니다(새 버전 알림과 다운로드 링크 지원). |
| macOS 설치 버전(Universal) | `PickleLink-<version>-macos-universal.dmg`를 열어 `PickleLink.app`을 `Applications`로 끌어다 놓습니다. |
| macOS 포터블(Universal) | `PickleLink-<version>-macos-universal.app.zip`을 내려받아 `PickleLink.app`을 바로 압축 해제합니다. |

같은 릴리스의 `SHA256SUMS.txt`로 내려받은 파일을 검증하세요. PickleLink 실행 파일과 설치 파일은 코드 서명이 되어 있지 않아 Windows에서 "알 수 없는 게시자" 안내가 나올 수 있습니다.

> **macOS 첫 실행 안내:** macOS 빌드는 ad-hoc 서명만 되어 있고 Apple Developer ID 공증을 받지 않아, 브라우저로 내려받은 빌드는 Gatekeeper가 처음 실행을 막습니다.
> 1. `PickleLink.app`을 한 번 열어 본 뒤 **시스템 설정 → 개인정보 보호 및 보안**의 **보안** 항목에서 **그래도 열기**를 누릅니다.
> 2. macOS Sequoia(15 이상)에서 "손상되어 열 수 없습니다"라고 나오면 터미널에서 격리 속성을 한 번 지워 주세요.
>    ```bash
>    xattr -dr com.apple.quarantine /Applications/PickleLink.app
>    ```

실행 파일 이름(`muse-connector`), 데이터 폴더(`~/.muse-bridge`), `MUSE_CONNECTOR_*` 환경 변수는 원본과의 호환을 위해 그대로 쓰지만, 앱 식별자는 `io.github.cheapbutsimilar.picklelink`로 분리했습니다. 데이터 폴더는 여전히 공유하므로 원본 MuseLink와 같은 PC에 함께 설치하면 설정·토큰을 함께 쓰고 동시에 실행할 수는 없습니다.

## 빠른 시작

기본 연결 방식을 쓰려면 먼저 [Tailscale](https://tailscale.com/download)을 설치하고 로그인하세요.

1. 「개요」 또는 「연결」 화면에서 **안내 시작**을 누릅니다.
2. 권한을 줄 폴더나 디스크를 고릅니다. 디스크 방식은 사용 가능한 로컬 고정 디스크가 모두 선택된 상태로 시작하며, 메뉴를 열어 범위를 줄일 수 있습니다.
3. 피클 전용 토큰을 생성합니다. 안내에 따라 Funnel 권한을 허용하고 연결을 시작하면, 앱이 로컬 파일 서비스 상태와 Funnel 매핑만으로 공개 연결이 준비됐는지 확인합니다. 공유기(헤어핀 NAT) 때문에 본인 PC에서 자기 공개 주소로 접속하는 자체 점검은 실패할 수 있지만 외부 접속에는 영향이 없고, 실제 외부 접속은 피클이 처음 붙을 때 자동으로 확인됩니다. Funnel 권한에서 막히면 안내 화면의 준비 상태 체크리스트에서 ✗ 항목별 조치(정책 파일 `nodeAttrs`, HTTPS 인증서, MagicDNS, 노드 승인)를 따르거나([문제 해결](#문제-해결) 참고), 「설정 없이 바로 테스트 연결 쓰기」로 Cloudflare Quick Tunnel을 써서 연결을 마칠 수 있습니다(가입·도메인 불필요, 재시작 시 주소 변경).
4. 이 PC의 기기 이름을 저장한 뒤 「연결」 화면에서 **피클 연결 안내문 복사**를 누르고, 복사된 내용을 피클 채팅창에 그대로 붙여넣습니다.
5. 피클이 토큰을 요청하면 **전용 토큰 복사**를 눌러 붙여넣습니다. 피클은 먼저 `GET /agent/v1/health`로 연결을 확인합니다.
6. 권한 범위 안의 민감하지 않은 파일을 하나 골라, 피클이 돌려준 내용을 확인합니다.

### 피클 연결 안내문에 들어 있는 것

**피클 연결 안내문 복사** 버튼 하나로 다음 내용이 클립보드에 복사됩니다.

- 기기 이름, 터널 HTTPS 주소, API 접두사(`/agent/v1`)
- 토큰 자리 표시자 `<PICKLELINK_TOKEN>`과 토큰 취급 규칙 — **안내문에는 실제 토큰이 들어가지 않습니다.** 토큰은 **전용 토큰 복사**로 따로 전달합니다.
- 핵심 엔드포인트 요약(`/agent/v1/health`, `/roots`, `/search`, `/list`, `/read`, `/write`, `/mkdir`, `/exec`)
- 피클이 바로 실행해 볼 수 있는 `curl` / Python 예시와 첫 검증 지시

여러 PC를 연결할 때는 PC마다 서로 다른 기기 이름과 전용 토큰을 쓰고, 각 PC의 안내문을 따로 보내세요. 피클에게는 "노트북에서 `hello.txt` 찾아 줘"처럼 기기 이름을 지정해 요청합니다. 이미 연결한 기기의 이름을 바꾸려면 「연결」에서 새 이름을 저장한 뒤 이름 변경 안내문을 복사해 피클에 붙여넣으세요. 피클의 확인 요청이 도착하면 대기 상태가 자동으로 해제됩니다.

파일 색인은 권한을 처음 저장하면 백그라운드에서 만들어집니다. 「설정 → 데이터」에서 로컬 데이터, 색인 사용량/재생성, 로그 삭제/내보내기, 토큰 교체/폐기를 관리하고, 「설정 → 일반」에서 표시 언어, 로그인 시 자동 실행, 닫을 때 트레이로 최소화를 설정합니다.

## 문제 해결

### Tailscale Funnel이 초기 설정 2/4에서 멈출 때

2/4 「공개 연결 준비」는 `tailscale status --json`의 `Self.CapMap` 등을 읽어 부족한 항목을 ✓/✗ 체크리스트로 보여 줍니다. ✗ 항목만 위에서부터 처리한 뒤 **다시 점검**을 누르세요. 다시 점검은 상태만 읽으며 연결이나 Tailscale 설정을 바꾸지 않습니다.

| 항목 | 원인 | 조치 |
| --- | --- | --- |
| Tailscale 로그인됨 | 로그인되지 않았거나 Tailscale이 실행 중이 아님 | 트레이에서 로그인하고 연결 상태를 유지합니다(**Windows 로그인 안내**). |
| 이 기기 온라인 | 이 PC가 tailnet에 연결되지 않음 | 네트워크를 확인하고 트레이에서 다시 연결합니다. |
| 정책 파일에서 Funnel 허용(nodeAttrs) | 정책 파일에 `funnel` 노드 속성이 없음 | **정책 JSON 편집기 열기** → Access controls의 JSON editor에서 아래 스니펫을 최상위(예: `grants` 다음)에 붙여 넣고 저장합니다. |
| HTTPS 인증서 켜짐 | tailnet HTTPS 인증서가 꺼져 있음 | **DNS 설정 열기** → Network → DNS → HTTPS Certificates → Enable HTTPS |
| MagicDNS 켜짐 | MagicDNS가 꺼져 있음 | **DNS 설정 열기**에서 MagicDNS를 켭니다. |
| Funnel 443 포트 허용 | 이 기기에 허용된 Funnel 포트에 443이 없음 | 정책 파일의 Funnel 포트(`ports`)에 443을 포함합니다. |
| 이 기기 Funnel 승인됨 | 위 항목은 모두 갖췄지만 이 기기의 Funnel이 아직 허용되지 않음 | **노드 권한 페이지 열기**(`/f/funnel?node=…`)에서 허용합니다. |

```json
"nodeAttrs": [
	{
		"target": ["autogroup:member"],
		"attr":   ["funnel"],
	},
],
```

- 정책 파일은 HuJSON 형식이라 마지막 쉼표를 그대로 둬도 됩니다. 노드 권한 페이지로는 정책 파일(`nodeAttrs`)이나 HTTPS 인증서 문제가 해결되지 않으므로, ✗ 항목에 맞는 페이지를 여세요.
- 정책을 바꿔도 이 기기에 바로 반영되지 않을 수 있습니다. 필요하면 터미널에서 `tailscale down` 후 `tailscale up`을 직접 실행하세요. 연결이 잠시 끊기므로 PickleLink는 이 명령을 자동으로 실행하지 않습니다.
- 첫 연결은 HTTPS 인증서 발급 때문에 수십 초 걸릴 수 있습니다. 앱은 이 대기를 권한 실패로 보지 않고 「인증서 발급 대기」로 표시합니다.
- Funnel 도메인의 DNS가 전파되기까지 최대 10분 걸릴 수 있습니다.
- 공개 연결은 준비됐는데도 「본인 PC에서 자기 공개 주소 접속(자체 점검)」만 실패한다면 대부분 공유기의 헤어핀 NAT(루프백) 제한입니다. 외부 접속은 정상이므로 그대로 피클에 연결해 보세요. 실제 확인은 피클이 처음 접속할 때 자동으로 완료됩니다.
- 당장 설정하기 어렵다면 **설정 없이 바로 테스트 연결 쓰기**로 Cloudflare Quick Tunnel을 먼저 사용할 수 있습니다.

## API 빠른 참조

모든 `/agent/v1` 요청에는 `Authorization: Bearer <PICKLELINK_TOKEN>` 헤더가 필요합니다. 전용 토큰이 없는 요청은 HTTP 401을 받습니다.

| 엔드포인트 | 설명 |
| --- | --- |
| `GET /agent/v1/health` | 연결 확인. `ok`, `service`, `version`, 검색/읽기/쓰기 권한 여부(`access`)를 반환합니다. |
| `GET /agent/v1/roots` | 작업별로 권한이 부여된 별칭 목록. |
| `POST /agent/v1/search` | 파일 이름 검색(`{"name":"이름 일부","limit":30}`). Windows에서는 Everything 기반 고속 검색을 사용합니다. |
| `GET /agent/v1/list` · `GET /agent/v1/read` | 폴더 나열 / 파일 읽기(`root`, `path`). 큰 파일은 `raw=1`, `offset`/`limit` 분할 스트리밍. |
| `POST /agent/v1/write` · `POST /agent/v1/mkdir` | 원자적 파일 쓰기(최대 10 MiB) / 폴더 생성. |
| `POST /agent/v1/exec` | Windows 전용, 기본 꺼짐. 쓰기 제한 샌드박스와 로컬 승인 아래에서 명령을 실행합니다. |

```bash
BASE="https://<터널 호스트>"
TOKEN="<PICKLELINK_TOKEN>"
curl -sS "$BASE/agent/v1/health" -H "Authorization: Bearer $TOKEN"
curl -sS -X POST "$BASE/agent/v1/search" -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" -d '{"name":"hello","limit":10}'
curl -sS -G "$BASE/agent/v1/read" -H "Authorization: Bearer $TOKEN" \
  --data-urlencode "root=<별칭>" --data-urlencode "path=hello.txt"
```

## 권한과 연결 경계

- **파일 및 민감 경로 보호**: 피클의 파일 작업은 저장된 권한 범위와 현재 OS 계정의 권한을 따릅니다. 자격 증명 폴더, 토큰이 든 설정 파일, 브라우저 자격 증명 저장소(`~/.muse-bridge`, `~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.docker`, `~/.kube`, `~/.azure`, gcloud, `~/.npmrc`, `~/.pypirc`, macOS `~/Library/Keychains`, Chrome / Edge / Firefox 자격 증명 폴더 등)는 기본으로 제외되고, 시스템 폴더, 시작 프로그램/자동 실행 폴더, 셸 프로필, `.gitconfig`, 앱 폴더(macOS `.app` 번들 포함)는 기본으로 쓰기가 막힙니다. 읽기와 원자적 쓰기는 열린 OS 핸들로 실제 경로와 속성을 검증한 뒤 수행됩니다.
- **작업 공간별 쓰기 제한 샌드박스**: 로컬 명령 실행은 기본으로 꺼져 있으며 「파일 권한」에서 켤 수 있습니다(켠 뒤에는 연결 안내문을 다시 복사해 피클에 보내세요). 명령은 Windows 쓰기 제한 샌드박스(`CreateRestrictedToken(WRITE_RESTRICTED)` + `JobObject` 메모리·프로세스 수 한도, 실행 시간 제한은 런타임 폴링으로 적용) 안에서 작업 공간마다 SHA-256으로 파생한 고유 SID로 실행됩니다. 쓰기는 대상 프로젝트 하위 폴더와 작업별 격리 임시 폴더로 제한됩니다(드라이브 루트는 거부). 다만 제한 토큰에는 `Everyone`(S-1-1-0)과 `RESTRICTED`(S-1-5-12) SID도 포함되므로, 이 SID에 쓰기를 허용한 위치(누구나 쓸 수 있는 공유 폴더 등)는 여전히 쓸 수 있습니다. 샌드박스는 쓰기만 제한하며 읽기는 실행 사용자의 권한으로 수행됩니다. 샌드박스 초기화에 실패하면 샌드박스 없이 실행하지 않고 그대로 실패합니다.
- **3단계 위험 모델과 로컬 승인 창**:
  - **자동 허용**: 읽기 전용 명령과 일반적인 빌드/테스트 명령(`git status`/`diff`/`log`, `cargo test`/`check`, `pnpm build`, `pytest` 등)은 방해 없이 실행됩니다.
  - **프로젝트별 세션 승인**: 프로젝트에서 처음 `powershell`/`cmd`를 쓰거나, 패키지를 설치·변경하거나, `git push`를 하면 PickleLink 창이 앞으로 나와 승인을 요청합니다(120초 안에 답하지 않으면 거부). **이번만 허용** 또는 **이번 세션 동안 이 프로젝트 허용**(4시간 유효, 폴더 단위, 「파일 권한」에서 언제든 회수 가능)을 고를 수 있습니다.
  - **항상 1회 확인**: 민감한 경로, 상위 폴더 이동(`..`), 강제 푸시, 재귀/강제 삭제, 시스템 관리 도구, 난독화된 스크립트, 샌드박스 밖 실행 요청은 매번 한 번씩 승인해야 하며 세션 승인이 적용되지 않습니다.
- **즉시 차단, 토큰 가림, 깔끔한 종료**: 명령 실행을 끄거나, 연결을 일시중지하거나, 토큰을 교체·폐기하면 실행 중인 명령과 대기 중인 승인이 즉시 취소되고 하위 프로세스 트리가 종료됩니다. 감사·실행 로그에서는 `mfa_` 토큰이 자동으로 가려집니다. PickleLink를 종료하면 관리 중인 `Everything.exe`, `cloudflared`, 명령 하위 프로세스가 함께 정리됩니다.
- **권한 변경과 이전 버전 호환**: 처음 권한을 주면 피클은 그 범위에서 검색·읽기·쓰기를 할 수 있습니다. 폴더 방식으로 바꾸면 이전 권한에 포함된 작업만 유지되고, 폴더에서 디스크 방식으로 바꿀 때는 선택한 디스크에 모든 작업을 허용하는지 확인해야 합니다. 이전 읽기 전용 File Bridge 설정은 이전 API(`/api/*`)에만 적용됩니다.
- **토큰과 터널**: 연결 안내문에는 토큰이 들어가지 않습니다. 전용 토큰은 피클이 요청할 때에만 따로 전달하고, 공개된 곳에 붙여넣지 마세요. 접근을 멈추려면 연결을 일시중지하거나 토큰을 폐기하고, 토큰을 교체했다면 피클에 새 토큰을 다시 전달하세요. Cloudflare 네임드 터널에는 계정에 사용 가능한 도메인이 필요하며, 제공자를 바꿔 공개 주소가 달라지면 피클에도 새 주소를 알려 줘야 합니다.
- **파일 크기 제한과 큰 파일 읽기**: `/agent/v1/read`는 전체 파일 JSON 읽기를 **10 MiB**까지 지원하고, `offset`/`limit` 분할 읽기는 **전체 파일 크기 제한이 없습니다**(JSON 조각 기본 2 MiB / 최대 4 MiB, `if_match`/`ETag` 일관성 검사). `raw=1` 원본 스트리밍은 Base64 오버헤드 없이 요청당 최대 32 MiB까지 받을 수 있습니다(4 MiB를 넘으면 터널 안정성을 위해 4 MiB 조각 권장). 단일 파일 쓰기는 **10 MiB**, 이전 `/api/read`는 **2 MiB**로 제한됩니다.

## 소스에서 빌드

### Windows

Windows, WebView2, Node.js 22.12 이상, pnpm, Rust MSVC 툴체인, Visual Studio C++ Build Tools가 필요합니다. 저장소 루트에서 실행하세요.

```powershell
pnpm -C muse-connector install --frozen-lockfile
pnpm -C muse-connector tauri dev
```

개발 모드는 별도의 로컬 설정과 모의 연결을 사용합니다. 프런트엔드 빌드, 테스트, NSIS 설치 파일 생성은 다음과 같습니다.

```powershell
pnpm -C muse-connector build
cargo test --manifest-path muse-connector/src-tauri/Cargo.toml --locked
pnpm -C muse-connector tauri build --bundles nsis
```

설치 파일은 `muse-connector/src-tauri/target/release/bundle/nsis/`에 만들어집니다. `TAURI_SIGNING_PRIVATE_KEY` 없이 서명되지 않은 로컬 설치 파일을 만들려면 `--config '{\"bundle\":{\"createUpdaterArtifacts\":false}}'`를 덧붙이고, 실행 파일만 필요하면 `pnpm -C muse-connector tauri build --no-bundle`로 `muse-connector/src-tauri/target/release/muse-connector.exe`를 만드세요.

### Linux

Rust 툴체인, Node.js 22.12 이상, pnpm과 다음 시스템 패키지가 필요합니다. Debian/Ubuntu 기준:

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev libsoup-3.0-dev libxdo-dev libssl-dev
```

저장소 루트에서:

```bash
pnpm -C muse-connector install --frozen-lockfile
pnpm -C muse-connector build
cargo test --manifest-path muse-connector/src-tauri/Cargo.toml --locked
pnpm -C muse-connector tauri build --no-bundle
```

릴리스 바이너리는 `muse-connector/src-tauri/target/release/muse-connector`에 만들어집니다.

**설정:** Linux용 Tailscale을 설치하고 `sudo tailscale set --operator=$USER`를 한 번 실행하세요. 그렇지 않으면 앱이 Funnel을 설정할 수 없습니다.

**제한:** 샌드박스 명령 실행(`exec`)은 Windows 전용이며, Linux에서는 꺼진 상태로 유지됩니다.

### macOS

Rust 툴체인, Node.js 22.12 이상, pnpm, Xcode Command Line Tools(`xcode-select --install`)가 필요합니다. 저장소 루트에서:

```bash
pnpm -C muse-connector install --frozen-lockfile
pnpm -C muse-connector build
cargo test --manifest-path muse-connector/src-tauri/Cargo.toml --locked
pnpm -C muse-connector tauri build --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

앱 번들은 `muse-connector/src-tauri/target/release/bundle/macos/`에 만들어집니다.

**설정:** Tailscale 앱을 공식 사이트나 Mac App Store에서 설치하고 로그인하세요. 앱 번들 안의 CLI와 Homebrew로 설치한 `tailscale` / `cloudflared`를 자동으로 찾습니다. **로컬 디스크 관리(전체 권한)**로 데스크탑, 문서, 다운로드 같은 보호된 폴더에 접근할 때는 macOS 알림에서 허용하거나 **시스템 설정 → 개인정보 보호 및 보안**에서 `PickleLink`에 접근 권한(또는 **전체 디스크 접근 권한**)을 주세요.

**제한:** 샌드박스 명령 실행(`exec`)은 Windows 전용이며, macOS에서는 꺼진 상태로 유지됩니다.

### 포크 유지보수 메모

- **자동 업데이트:** 업데이트 확인 주소는 이 포크의 GitHub Releases(`latest.json`)를 가리키고, `muse-connector/src-tauri/tauri.conf.json`의 Minisign 공개 키도 이 포크 자체 키(공개 키 ID `75F0A6572BEAD7C8`, 원본 MuseLink 공개 키는 더 이상 사용하지 않음)로 교체되어 있습니다. 개인 키는 저장소 Secret `TAURI_SIGNING_PRIVATE_KEY`에 있으며, 키를 다시 만들 때는 `pnpm -C muse-connector tauri signer generate`로 새 키 쌍을 만들어 공개 키를 `tauri.conf.json`에 넣고 개인 키를 같은 Secret에 다시 등록한 뒤 새 버전을 게시해야 합니다. 개인 키를 잃으면 이후 버전의 앱 내 업데이트 서명을 만들 수 없습니다.
- **내부 이름:** 크레이트/패키지 이름(`muse-connector`), 데이터 폴더(`~/.muse-bridge`), `MUSE_CONNECTOR_*` 환경 변수는 원본과의 호환과 테스트 안정성을 위해 그대로 둡니다. 앱 식별자만 `io.github.cheapbutsimilar.picklelink`로 분리해, Windows 앱 등록·설치 항목이 원본 MuseLink와 겹치지 않습니다.

## 피드백

PickleLink에 대한 버그 제보, 호환성 피드백, 기능 제안은 이 저장소의 GitHub Issues로 보내 주세요. PickleLink에만 해당하는 문제를 원본 MuseLink 프로젝트에 제보하지 말아 주세요.

## 라이선스와 크레딧

PickleLink는 [MIT License](./LICENSE)로 공개됩니다. 이 프로젝트는 [Aenvo/MuseLink](https://github.com/Aenvo/MuseLink)의 포크이며, `LICENSE`에 원본 저작권 표시(Copyright (c) 2026 Aenvo)를 그대로 유지합니다. 커넥터의 핵심 구현에 대한 공로는 모두 원본 작성자에게 있습니다. PickleLink는 커뮤니티 포크로, 원본 프로젝트와 제휴하거나 그 보증을 받은 것이 아닙니다.

이전 파일 API는 [muse-file-bridge](https://github.com/TTNAN/muse-file-bridge) v0.3 프로토콜을 기반으로 합니다. 서드파티 라이선스와 함께 배포되는 바이너리에 대한 고지는 [THIRD_PARTY_NOTICES.md](./THIRD_PARTY_NOTICES.md)를 참고하세요.
