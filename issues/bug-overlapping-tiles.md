

// bug on overlapping tiles
// https://gemini.google.com/app/15eb5c73fedd0c1f

It is the front end that render it incorrectly

Here is what the back end return :

{
  "player_id": 2,
  "username": "Player_2b2895",
  "units": [
    {
      "id": 2,
      "unit_type": "scout",
      "count": 1,
      "hp": 100,
      "location_mode": "planet_surface",
      "planet_id": 1,
      "planet_face": 0,
      "planet_u": 0,
      "planet_v": 13
    }
  ],
  "buildings": [],
  "tiles": [
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 0,
      "v": 11,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 0,
      "v": 12,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": 1,
      "planet_id": 1,
      "face": 0,
      "u": 0,
      "v": 13,
      "tile_type": "plains",
      "yield_quality": 0.882496178150177,
      "rare_deposit": null,
      "owner_player_id": 2
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 0,
      "v": 14,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 0,
      "v": 15,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 1,
      "v": 11,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 1,
      "v": 12,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 1,
      "v": 13,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 1,
      "v": 14,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 1,
      "v": 15,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 2,
      "v": 11,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 2,
      "v": 12,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 2,
      "v": 13,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 2,
      "v": 14,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    },
    {
      "id": -1,
      "planet_id": 1,
      "face": 0,
      "u": 2,
      "v": 15,
      "tile_type": "standard",
      "yield_quality": 1,
      "rare_deposit": null,
      "owner_player_id": null
    }
  ]
}
