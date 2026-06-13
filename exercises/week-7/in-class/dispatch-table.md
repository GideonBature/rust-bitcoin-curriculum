# Message Dispatch Table (IC7.2)

Fill during class — map each variant to handler function.

| Message variant | Handler | Response | Mutates chain? |
|---|---|---|---|
| `GetBlocks` | | | |
| `SubmitBlock` | | | |
| `BlockTemplate` | | | |
| *(your variants)* | | | |

## Questions for class

1. Which handlers need write lock vs read lock?
2. Which can run concurrently from multiple peers?
