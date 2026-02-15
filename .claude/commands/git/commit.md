---
model: haiku
allowed-tools: Bash(git add:*), Bash(git status:*), Bash(git commit:*)
description: gitコミットを作成する
---

## コンテキスト

- 現在の git ステータス: !`git status`
- 現在の git diff（ステージ済みおよび未ステージの変更）: !`git diff HEAD`
- 現在のブランチ: !`git branch --show-current`
- 最近のコミット: !`git log --oneline -10`

## タスク

1. git status を確認し、以下のすべてを分析する
   - ステージ済みの変更（Changes to be committed）
   - 未ステージの変更（Changes not staged for commit）
   - 新規ファイル（Untracked files）
2. これらすべての変更内容と性質を理解し、コミットすべき適切な粒度を判断する
3. 判断した粒度に基づいて、関連するファイルを git add する
   - 既存ファイルの変更だけでなく、新規ファイル（untracked files）も忘れずに追加する
   - 必要に応じて複数回に分けてコミットする場合は、その旨を説明する
4. 追加した変更内容に基づいて、3 つのコミットメッセージ候補を生成する
   - 各候補は簡潔かつ明確で、変更の本質を捉えたものにする
   - Conventional Commits 形式を優先する（feat:, fix:, docs:, refactor: など）
5. 3 つの候補から最も適切なコミットメッセージを選び、その選択理由を説明する
6. 選択したコミットメッセージを使用して git commit を実行する

## 制約

- コミット前に許可を求める必要はない
- コミットメッセージは日本語で記載すること
