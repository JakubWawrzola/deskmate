"""Sensors a client declares: what makes one a measurement."""

from __future__ import annotations

from homeassistant.core import HomeAssistant
from pytest_homeassistant_custom_component.common import MockConfigEntry

from .link_client import Connect
from .test_session import declare, entity_id

MEMORY_SENSOR = {
    "key": "memory_used",
    "kind": "sensor",
    "name": "Memory used",
    "unit": "MiB",
    "state_class": "measurement",
}
# What Deskmate 0.9.5 sends for a drive's health: a text, declared as a
# measurement by mistake.
HEALTH_SENSOR = {
    "key": "disk_0_health",
    "kind": "sensor",
    "name": "Disk 0 health",
    "state_class": "measurement",
}


async def test_a_text_sensor_declared_as_a_measurement_still_shows_its_text(
    hass: HomeAssistant, entry: MockConfigEntry, connect: Connect
) -> None:
    client = await connect()
    await declare(hass, client, [MEMORY_SENSOR, HEALTH_SENSOR])
    await client.send(
        {"t": "state", "s": {"memory_used": 8123, "disk_0_health": "Healthy"}}
    )
    await client.sync()
    await hass.async_block_till_done()

    health = hass.states.get(entity_id(hass, entry, "sensor", "disk_0_health"))
    assert health.state == "Healthy"
    assert "state_class" not in health.attributes

    memory = hass.states.get(entity_id(hass, entry, "sensor", "memory_used"))
    assert memory.state == "8123"
    assert memory.attributes["state_class"] == "measurement"
