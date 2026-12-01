#include <stdio.h>
#include <stdlib.h> // for EXIT_FAILURE

// 二进制数据（十六进制直观）
static const unsigned char binary_data[] = {
    0xDE, 0xAD, 0xBE, 0xEF, 0x01, 0x02, 0x03, 0x04, 0xFF, 0x00, 0xAA, 0x55,
};

int main(int argc, char *argv[]) {
  const char *out_name = (argc > 1) ? argv[1] : "output.bin";
  FILE *fp = NULL;

  // 使用 fopen_s 安全打开文件（二进制写入模式）
  errno_t err = fopen_s(&fp, out_name, "wb");
  if (err != 0) {
    // 错误信息可用 strerror(err) 或 perror，但 perror 不直接支持 errno_t
    fprintf(stderr, "无法打开文件 '%s'，错误码: %d\n", out_name, err);
    return EXIT_FAILURE;
  }

  size_t len = sizeof(binary_data);
  size_t written = fwrite(binary_data, 1, len, fp);
  if (written != len) {
    fprintf(stderr, "写入文件失败 (期望 %zu 字节，实际 %zu 字节)\n", len,
            written);
    fclose(fp);
    return EXIT_FAILURE;
  }

  fclose(fp);
  printf("成功写入 %zu 字节到 '%s'\n", written, out_name);
  return 0;
}
