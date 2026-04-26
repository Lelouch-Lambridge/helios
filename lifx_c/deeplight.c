#include <arpa/inet.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

#define LIFX_PORT 56700

typedef struct {
  uint16_t size;
  uint16_t protocol;
  uint32_t source;
} LifxFrameHeader;

typedef struct {
  uint8_t target_mac[6];
  uint8_t reserved[8];
  uint8_t flags;
  uint8_t sequence;
} LifxFrameAddress;

typedef struct {
  uint16_t message_type;
} LifxProtocolHeader;

typedef struct {
  // Color state
  uint16_t hue;
  uint16_t saturation;
  uint16_t brightness;
  uint16_t kelvin;

  // Power state
  uint16_t power;

  // Common parameters
  uint32_t duration;
  uint8_t needs_color_update;
  uint8_t needs_power_update;
} LightState;

void uint16_to_le(uint16_t value, uint8_t *buffer) {
  buffer[0] = value & 0xFF;
  buffer[1] = (value >> 8) & 0xFF;
}

void uint32_to_le(uint32_t value, uint8_t *buffer) {
  buffer[0] = value & 0xFF;
  buffer[1] = (value >> 8) & 0xFF;
  buffer[2] = (value >> 16) & 0xFF;
  buffer[3] = (value >> 24) & 0xFF;
}

void init_light_state(LightState *state) {
  state->hue = 20000;
  state->saturation = 0xFFFF;
  state->brightness = 0x7FFF;
  state->kelvin = 3500;
  state->power = 0xFFFF;
  state->duration = 0;
  state->needs_color_update = 0;
  state->needs_power_update = 0;
}

void set_hue(LightState *state, uint16_t hue) {
  state->hue = hue;
  state->needs_color_update = 1;
}

void set_saturation(LightState *state, uint16_t saturation) {
  state->saturation = saturation;
  state->needs_color_update = 1;
}

void set_brightness(LightState *state, uint16_t brightness) {
  state->brightness = brightness;
  state->needs_color_update = 1;
}

void set_temperature(LightState *state, uint16_t kelvin) {
  state->kelvin = kelvin;
  state->needs_color_update = 1;
}

void set_power(LightState *state, uint16_t power) {
  state->power = power;
  state->needs_power_update = 1;
}

void send_state(int sock, struct sockaddr_in *server, const uint8_t *target_mac,
                LightState *state) {
  uint8_t buffer[1024] = {0};
  const uint32_t source = 0x12345678;

  if (state->needs_power_update) {
    // Construct power packet
    LifxFrameHeader header = {38, 0x1400, source};
    memcpy(buffer, &header, sizeof(header));

    // Frame address
    memcpy(buffer + 8, target_mac, 6);
    buffer[23] = 1;  // Sequence number

    // Protocol header
    uint16_to_le(117, buffer + 32);  // SetPower message

    // Payload
    uint16_to_le(state->power, buffer + 36);

    sendto(sock, buffer, 38, 0, (struct sockaddr *)server, sizeof(*server));
    state->needs_power_update = 0;
  }

  if (state->needs_color_update) {
    // Construct color packet
    LifxFrameHeader header = {49, 0x1400, source};
    memcpy(buffer, &header, sizeof(header));

    // Frame address
    memcpy(buffer + 8, target_mac, 6);
    buffer[23] = 1;  // Sequence number

    // Protocol header
    uint16_to_le(102, buffer + 32);  // SetColor message

    // Payload
    buffer[36] = 0;  // Reserved
    uint16_to_le(state->hue, buffer + 37);
    uint16_to_le(state->saturation, buffer + 39);
    uint16_to_le(state->brightness, buffer + 41);
    uint16_to_le(state->kelvin, buffer + 43);
    uint32_to_le(state->duration, buffer + 45);

    sendto(sock, buffer, 49, 0, (struct sockaddr *)server, sizeof(*server));
    state->needs_color_update = 0;
  }
}

int main() {
  int sock;
  struct sockaddr_in server1;
  struct sockaddr_in server2;
  const char *bulb_ip1 = "192.168.1.232";
  const char *bulb_ip2 = "192.168.1.161";
  uint8_t target_mac1[6] = {0xD0, 0x73, 0xD5,
                            0x70, 0x70, 0xA2};  // Fixed MAC for bulb1
  uint8_t target_mac2[6] = {0xD0, 0x73, 0xD5, 0x6D, 0x79, 0xB9};
  LightState state1, state2;  // Separate states for each bulb

  if ((sock = socket(AF_INET, SOCK_DGRAM, 0)) < 0) {
    perror("Socket creation failed");
    return EXIT_FAILURE;
  }

  memset(&server1, 0, sizeof(server1));
  memset(&server2, 0, sizeof(server2));
  server1.sin_family = AF_INET;
  server2.sin_family = AF_INET;
  server1.sin_port = htons(LIFX_PORT);
  server2.sin_port = htons(LIFX_PORT);
  server1.sin_addr.s_addr = inet_addr(bulb_ip1);
  server2.sin_addr.s_addr = inet_addr(bulb_ip2);

  // Initialize and configure states separately
  init_light_state(&state1);
  init_light_state(&state2);

  // Configure state1 (bulb1)
  set_hue(&state1, 30000);
  set_saturation(&state1, 0x8000);
  set_brightness(&state1, 0x7FFF);
  set_power(&state1, 0x0000);

  // Configure state2 (bulb2)
  set_hue(&state2, 30000);
  set_saturation(&state2, 0x8000);
  set_brightness(&state2, 0x7FFF);
  set_power(&state2, 0x0000);

  // Send commands for both bulbs
  send_state(sock, &server1, target_mac1, &state1);
  send_state(sock, &server2, target_mac2, &state2);

  close(sock);
  return EXIT_SUCCESS;
}