# Đảm bảo dữ liệu không mất trong F:\wallettrack

## ⚠️ Cập nhật 25/08/2026 — bind-mount thô KHÔNG hoạt động, đã đổi cách

Kế hoạch ban đầu (bind-mount `F:\wallettrack\data\postgres` thẳng vào
container Postgres) **đã thử và thất bại thật** khi chạy `npm run dev`
trong WSL2:

```
initdb: error: could not change permissions of directory
"/var/lib/postgresql/data": Operation not permitted
```

**Nguyên nhân**: bind-mount 1 thư mục nằm trên ổ Windows (`F:\...`) vào
container qua WSL2 dùng giao thức **drvfs/9p** — giao thức này không hỗ
trợ đầy đủ quyền POSIX (chmod/chown không có tác dụng thật). Postgres bắt
buộc phải tự set quyền sở hữu thư mục data lúc `initdb` → luôn thất bại →
container crash loop vô hạn. Đây là giới hạn kỹ thuật đã biết của
Postgres + Docker Desktop + Windows drive qua WSL2, không phải lỗi cấu
hình sửa được bằng chmod tay.

## Cách đúng: named volume (live) + backup định kỳ bằng pg_dump (an toàn)

Giữ nguyên Postgres chạy trên **Docker named volume** (`db_data`, nằm
trong ext4 nội bộ của WSL2 — có đầy đủ quyền POSIX, ổn định, đây cũng là
mặc định mà Envio tự sinh ra, không cần sửa `generated/docker-compose.yaml`
nữa). Để vẫn đạt đúng mục tiêu gốc (không mất dữ liệu nếu gỡ Docker/reset
WSL/`docker system prune --volumes`), dùng `pg_dump` xuất bản sao định kỳ
ra `F:\wallettrack\data\postgres-backup\*.sql` — đây là cách chuẩn để
backup Postgres (an toàn hơn hẳn copy trực tiếp file dữ liệu sống, vốn dễ
hỏng nếu copy trong lúc DB đang ghi).

**Lệnh backup thủ công (chạy trong WSL, khi cần):**
```bash
mkdir -p /mnt/f/wallettrack/data/postgres-backup
docker exec generated-envio-postgres-1 pg_dump -U postgres envio-dev \
  > /mnt/f/wallettrack/data/postgres-backup/backup-$(date +%Y%m%d-%H%M%S).sql
```

**Khôi phục từ backup (nếu cần):**
```bash
cat /mnt/f/wallettrack/data/postgres-backup/backup-XXXXXXXX.sql | \
  docker exec -i generated-envio-postgres-1 psql -U postgres envio-dev
```

❌ **CHƯA LÀM**: tự động hoá backup này thành cronjob định kỳ (vd mỗi
ngày) — hiện chỉ có lệnh thủ công ở trên. Cần thêm nếu muốn backup không
cần nhớ chạy tay.

## Việc KHÔNG cần làm

- Không cần deploy lên Envio Hosted Service chỉ để tránh mất dữ liệu —
  càng chạy local càng an toàn.
- Không cần bind-mount thô nữa — đã xác nhận không khả thi trên
  Windows/WSL2, đừng thử lại theo hướng cũ.
